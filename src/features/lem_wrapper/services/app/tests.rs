use super::{
    APP_TITLE, ERROR_RECOVERY, INITIAL_WINDOW_SIZE, LOADING_MESSAGE, LemApp, Theme, WebviewStatus,
    lem_window_icon, lem_window_settings, startup_error_message,
};
use crate::features::lem_wrapper::services::webview::WebviewError;

#[test]
fn app_defaults_match_lem_shell() {
    assert_eq!(APP_TITLE, "Lem");
    assert_eq!(LOADING_MESSAGE, "Loading Lem...");
    assert_eq!(INITIAL_WINDOW_SIZE.width, 420.0);
    assert_eq!(INITIAL_WINDOW_SIZE.height, 900.0);
}

#[test]
fn app_window_uses_bundled_icon() {
    let settings = lem_window_settings();

    assert!(settings.icon.is_some());
}

#[test]
fn app_window_does_not_exit_on_close_request() {
    let settings = lem_window_settings();

    assert!(!settings.exit_on_close_request);
}

#[test]
fn bundled_icon_decodes() {
    let icon = lem_window_icon().expect("bundled icon should decode in tests");
    let (_rgba, size) = icon.into_raw();

    assert_eq!(size.width, 512);
    assert_eq!(size.height, 512);
}

#[test]
fn app_starts_with_pending_webview_status() {
    let app = LemApp::default();

    assert_eq!(app.webview_status, WebviewStatus::Pending);
    assert!(app.main_window_id.is_none());
}

#[test]
fn app_ready_style_lets_webview_surface_show_through() {
    let app = LemApp {
        webview_status: WebviewStatus::Ready,
        main_window_id: None,
    };
    let style = app.style(&Theme::Dark);

    assert_eq!(style.background_color, iced::Color::TRANSPARENT);
}

#[test]
fn app_pending_style_keeps_visible_loading_background() {
    let app = LemApp::default();
    let style = app.style(&Theme::Dark);

    assert_ne!(style.background_color, iced::Color::TRANSPARENT);
}

#[test]
fn startup_error_message_includes_recovery_action() {
    let message = startup_error_message(WebviewError::AppDataDirectoryUnavailable);

    assert!(message.contains("app data directory"));
    assert!(message.contains(ERROR_RECOVERY));
}
