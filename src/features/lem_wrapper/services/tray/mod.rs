use std::cell::RefCell;

use thiserror::Error;
use tray_icon::menu::{Menu, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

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

    let menu = Menu::new();
    menu.append(&open_item)?;
    menu.append(&quit_item)?;

    let tray = TrayIconBuilder::new()
        .with_tooltip(TRAY_TOOLTIP)
        .with_menu(Box::new(menu))
        .with_icon(decode_icon()?)
        .build()?;

    Ok(TrayState { _tray: tray })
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

#[cfg(test)]
mod tests {
    use super::decode_icon;

    #[test]
    fn decode_icon_returns_tray_icon() {
        assert!(decode_icon().is_ok());
    }
}
