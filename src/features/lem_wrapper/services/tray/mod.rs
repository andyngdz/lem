use std::cell::RefCell;

use image::imageops::FilterType;
use thiserror::Error;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

const APP_NAME: &str = "Lem";
const LEM_ICON_PNG: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/lem.png"));
const OPEN_MENU_ID: &str = "lem-open";
const SIGN_OUT_MENU_ID: &str = "lem-sign-out";
const QUIT_MENU_ID: &str = "lem-quit";
const TRAY_ICON_SIZE: u32 = 64;

thread_local! {
    static TRAY_RUNTIME: RefCell<Option<TrayRuntime>> = const { RefCell::new(None) };
}

/// User actions emitted by the Lem tray icon and menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrayAction {
    Open,
    SignOut,
    Quit,
}

/// Errors returned while building the Lem tray icon.
#[derive(Debug, Error)]
pub(crate) enum TrayError {
    #[error("failed to decode bundled Lem tray icon")]
    DecodeIcon(#[from] image::ImageError),

    #[error("bundled Lem tray icon is invalid")]
    BuildIcon(#[from] tray_icon::BadIcon),

    #[error("failed to build Lem tray menu")]
    BuildMenu(#[from] tray_icon::menu::Error),

    #[error("failed to build Lem tray icon")]
    BuildTray(#[from] tray_icon::Error),
}

struct TrayRuntime {
    _tray_icon: TrayIcon,
    open_menu_id: MenuId,
    sign_out_menu_id: MenuId,
    quit_menu_id: MenuId,
}

/// Builds the Lem tray icon once for the current UI thread.
pub(crate) fn ensure_built() -> Result<(), TrayError> {
    TRAY_RUNTIME.with(|runtime_cell| {
        if runtime_cell.borrow().is_some() {
            return Ok(());
        }

        runtime_cell.replace(Some(build_runtime()?));
        Ok(())
    })
}

/// Drains tray and menu events into app actions.
pub(crate) fn poll_actions() -> Vec<TrayAction> {
    let mut tray_actions = Vec::new();

    while let Ok(menu_event) = MenuEvent::receiver().try_recv() {
        if let Some(tray_action) = runtime_menu_action(menu_event.id()) {
            tray_actions.push(tray_action);
        }
    }

    while let Ok(tray_event) = TrayIconEvent::receiver().try_recv() {
        if let Some(tray_action) = tray_click_action(&tray_event) {
            tray_actions.push(tray_action);
        }
    }

    tray_actions
}

fn build_runtime() -> Result<TrayRuntime, TrayError> {
    let open_item = MenuItem::with_id(OPEN_MENU_ID, "Open Lem", true, None);
    let sign_out_item = MenuItem::with_id(SIGN_OUT_MENU_ID, "Sign out", true, None);
    let quit_item = MenuItem::with_id(QUIT_MENU_ID, "Quit", true, None);
    let open_menu_id = open_item.id().clone();
    let sign_out_menu_id = sign_out_item.id().clone();
    let quit_menu_id = quit_item.id().clone();
    let tray_menu = Menu::new();
    tray_menu.append_items(&[&open_item, &sign_out_item, &quit_item])?;

    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip(APP_NAME)
        .with_icon(decode_icon()?)
        .build()?;

    Ok(TrayRuntime {
        _tray_icon: tray_icon,
        open_menu_id,
        sign_out_menu_id,
        quit_menu_id,
    })
}

fn decode_icon() -> Result<Icon, TrayError> {
    let icon = image::load_from_memory_with_format(LEM_ICON_PNG, image::ImageFormat::Png)?
        .resize_exact(TRAY_ICON_SIZE, TRAY_ICON_SIZE, FilterType::Lanczos3)
        .into_rgba8();

    Ok(Icon::from_rgba(icon.to_vec(), icon.width(), icon.height())?)
}

fn runtime_menu_action(selected_menu_id: &MenuId) -> Option<TrayAction> {
    TRAY_RUNTIME.with(|runtime_cell| {
        runtime_cell.borrow().as_ref().and_then(|runtime| {
            menu_action(
                &runtime.open_menu_id,
                &runtime.sign_out_menu_id,
                &runtime.quit_menu_id,
                selected_menu_id,
            )
        })
    })
}

fn menu_action(
    open_menu_id: &MenuId,
    sign_out_menu_id: &MenuId,
    quit_menu_id: &MenuId,
    selected_menu_id: &MenuId,
) -> Option<TrayAction> {
    if selected_menu_id == open_menu_id {
        return Some(TrayAction::Open);
    }

    if selected_menu_id == sign_out_menu_id {
        return Some(TrayAction::SignOut);
    }

    if selected_menu_id == quit_menu_id {
        return Some(TrayAction::Quit);
    }

    None
}

fn tray_click_action(tray_event: &TrayIconEvent) -> Option<TrayAction> {
    match tray_event {
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } => Some(TrayAction::Open),
        // Rule Ignore: RUST007
        // Reason: TrayIconEvent is an external non-exhaustive enum, so future variants need a fallback.
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use tray_icon::menu::MenuId;

    use super::{TrayAction, decode_icon, menu_action};

    #[test]
    fn tray_icon_decodes_from_bundled_asset() {
        assert!(decode_icon().is_ok());
    }

    #[test]
    fn menu_action_maps_open_item() {
        let open_menu_id = MenuId::new("open");
        let sign_out_menu_id = MenuId::new("sign-out");
        let quit_menu_id = MenuId::new("quit");

        assert_eq!(
            menu_action(
                &open_menu_id,
                &sign_out_menu_id,
                &quit_menu_id,
                &open_menu_id
            ),
            Some(TrayAction::Open)
        );
    }

    #[test]
    fn menu_action_maps_sign_out_item() {
        let open_menu_id = MenuId::new("open");
        let sign_out_menu_id = MenuId::new("sign-out");
        let quit_menu_id = MenuId::new("quit");

        assert_eq!(
            menu_action(
                &open_menu_id,
                &sign_out_menu_id,
                &quit_menu_id,
                &sign_out_menu_id
            ),
            Some(TrayAction::SignOut)
        );
    }

    #[test]
    fn menu_action_maps_quit_item() {
        let open_menu_id = MenuId::new("open");
        let sign_out_menu_id = MenuId::new("sign-out");
        let quit_menu_id = MenuId::new("quit");

        assert_eq!(
            menu_action(
                &open_menu_id,
                &sign_out_menu_id,
                &quit_menu_id,
                &quit_menu_id
            ),
            Some(TrayAction::Quit)
        );
    }

    #[test]
    fn menu_action_ignores_unknown_item() {
        let open_menu_id = MenuId::new("open");
        let sign_out_menu_id = MenuId::new("sign-out");
        let quit_menu_id = MenuId::new("quit");
        let unknown_menu_id = MenuId::new("unknown");

        assert_eq!(
            menu_action(
                &open_menu_id,
                &sign_out_menu_id,
                &quit_menu_id,
                &unknown_menu_id
            ),
            None
        );
    }
}
