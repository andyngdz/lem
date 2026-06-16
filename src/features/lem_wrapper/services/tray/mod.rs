use std::cell::RefCell;

use thiserror::Error;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

const TRAY_TOOLTIP: &str = "Lem";
const OPEN_MENU_LABEL: &str = "Open Lem";
const QUIT_MENU_LABEL: &str = "Quit";
const TRAY_ICON_EDGE: u32 = 64;
static TRAY_ICON_PNG: &[u8] =
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/lem.png"));

thread_local! {
    static TRAY: RefCell<Option<TrayState>> = const { RefCell::new(None) };
}

struct TrayState {
    // The tray icon removes itself from the system tray when dropped, so the
    // handle is kept alive here for the lifetime of the process.
    _tray: TrayIcon,
    open_id: MenuId,
    quit_id: MenuId,
}

/// A user request issued from the system tray.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrayAction {
    /// Show and focus the application window.
    Open,
    /// Quit the application.
    Quit,
}

/// Errors returned when the system tray icon cannot be created.
#[derive(Debug, Error)]
pub(crate) enum TrayError {
    #[error("failed to decode the bundled tray icon")]
    DecodeIcon(#[from] image::ImageError),

    #[error("failed to build the tray icon image")]
    Icon(#[from] tray_icon::BadIcon),

    #[error("failed to build the tray menu")]
    Menu(#[from] tray_icon::menu::Error),

    #[error("failed to create the system tray icon")]
    Create(#[from] tray_icon::Error),
}

/// Builds the system tray icon and menu once; later calls are no-ops.
pub(crate) fn ensure_built() -> Result<(), TrayError> {
    TRAY.with(|tray_cell| {
        if tray_cell.borrow().is_some() {
            return Ok(());
        }

        let tray_state = build_tray()?;
        tray_cell.borrow_mut().replace(tray_state);
        Ok(())
    })
}

fn build_tray() -> Result<TrayState, TrayError> {
    let open_item = MenuItem::new(OPEN_MENU_LABEL, true, None);
    let quit_item = MenuItem::new(QUIT_MENU_LABEL, true, None);
    let open_id = open_item.id().clone();
    let quit_id = quit_item.id().clone();

    let menu = Menu::new();
    menu.append(&open_item)?;
    menu.append(&quit_item)?;

    let tray = TrayIconBuilder::new()
        .with_tooltip(TRAY_TOOLTIP)
        .with_menu(Box::new(menu))
        .with_icon(decode_icon()?)
        .build()?;

    Ok(TrayState {
        _tray: tray,
        open_id,
        quit_id,
    })
}

fn decode_icon() -> Result<Icon, TrayError> {
    let icon_image = image::load_from_memory(TRAY_ICON_PNG)?
        .resize_exact(
            TRAY_ICON_EDGE,
            TRAY_ICON_EDGE,
            image::imageops::FilterType::Lanczos3,
        )
        .into_rgba8();
    let (width, height) = icon_image.dimensions();

    Ok(Icon::from_rgba(icon_image.into_raw(), width, height)?)
}

/// Drains pending tray and menu events into the actions they request.
pub(crate) fn poll_actions() -> Vec<TrayAction> {
    let mut actions = Vec::new();

    TRAY.with(|tray_cell| {
        let tray_borrow = tray_cell.borrow();
        let Some(tray_state) = tray_borrow.as_ref() else {
            return;
        };

        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if let Some(action) = menu_action(&tray_state.open_id, &tray_state.quit_id, &event.id) {
                actions.push(action);
            }
        }

        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if let Some(action) = tray_click_action(&event) {
                actions.push(action);
            }
        }
    });

    actions
}

fn menu_action(open_id: &MenuId, quit_id: &MenuId, event_id: &MenuId) -> Option<TrayAction> {
    if event_id == open_id {
        Some(TrayAction::Open)
    } else if event_id == quit_id {
        Some(TrayAction::Quit)
    } else {
        None
    }
}

fn tray_click_action(event: &TrayIconEvent) -> Option<TrayAction> {
    match event {
        // A left-button release on the icon reopens the window.
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } => Some(TrayAction::Open),
        // Rule Ignore: RUST007
        // Reason: `TrayIconEvent` is an external #[non_exhaustive] enum, so a
        // wildcard fallback arm is required by the compiler.
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use tray_icon::menu::MenuId;

    use super::{TrayAction, decode_icon, menu_action};

    #[test]
    fn decode_icon_returns_tray_icon() {
        assert!(decode_icon().is_ok());
    }

    #[test]
    fn menu_action_maps_open_quit_and_unknown_ids() {
        let open_id = MenuId::new("open");
        let quit_id = MenuId::new("quit");

        assert_eq!(
            menu_action(&open_id, &quit_id, &open_id),
            Some(TrayAction::Open)
        );
        assert_eq!(
            menu_action(&open_id, &quit_id, &quit_id),
            Some(TrayAction::Quit)
        );
        assert_eq!(menu_action(&open_id, &quit_id, &MenuId::new("other")), None);
    }
}
