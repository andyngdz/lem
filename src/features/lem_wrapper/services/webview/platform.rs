use super::WebviewError;
#[cfg(target_os = "windows")]
use crate::features::lem_wrapper::domain::NotificationIpc;
#[cfg(target_os = "windows")]
use crate::features::lem_wrapper::services::notifications::show_native_notification;

#[cfg(target_os = "windows")]
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
    COREWEBVIEW2_PERMISSION_STATE_ALLOW, ICoreWebView2, ICoreWebView2_24,
    ICoreWebView2Notification,
};
#[cfg(target_os = "windows")]
use webview2_com::{NotificationReceivedEventHandler, PermissionRequestedEventHandler, take_pwstr};
#[cfg(target_os = "windows")]
use windows_core::{Interface, PWSTR};
#[cfg(target_os = "windows")]
use wry::WebViewExtWindows;

#[cfg(target_os = "linux")]
/// Initializes GTK before WebKitGTK creates the native webview.
pub(super) fn initialize() -> Result<(), WebviewError> {
    gtk::init().map_err(|error| WebviewError::GtkInit(error.to_string()))
}

#[cfg(not(target_os = "linux"))]
/// Initializes platform webview support on systems that do not need GTK setup.
pub(super) fn initialize() -> Result<(), WebviewError> {
    Ok(())
}

#[cfg(target_os = "windows")]
/// Configures WebView2 notification permission and native notification forwarding.
pub(super) fn configure_notifications(webview: &wry::WebView) {
    let webview = webview.webview();

    if let Err(error) = allow_web_notification_permission(&webview) {
        tracing::warn!(error = %error, "failed to allow WebView2 notification permission");
    }

    let Ok(notification_webview) = webview.cast::<ICoreWebView2_24>() else {
        tracing::warn!("WebView2 notification event API is unavailable");
        return;
    };

    if let Err(error) = forward_web_notifications(&notification_webview) {
        tracing::warn!(error = %error, "failed to register WebView2 notification forwarding");
    }
}

#[cfg(not(target_os = "windows"))]
/// Leaves browser notification handling unchanged on non-Windows platforms.
pub(super) fn configure_notifications(_webview: &wry::WebView) {}

#[cfg(target_os = "windows")]
fn allow_web_notification_permission(webview: &ICoreWebView2) -> webview2_com::Result<()> {
    let mut event_token = 0;

    // Rule Ignore: RUST011
    // Reason: WebView2 permission event registration is an FFI boundary on a Wry-owned WebView2 handle.
    unsafe {
        webview.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else {
                    return Ok(());
                };

                let mut permission_kind = COREWEBVIEW2_PERMISSION_KIND::default();
                args.PermissionKind(&mut permission_kind)?;

                if permission_kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS {
                    args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW)?;
                }

                Ok(())
            })),
            &mut event_token,
        )
    }?;

    Ok(())
}

#[cfg(target_os = "windows")]
fn forward_web_notifications(webview: &ICoreWebView2_24) -> webview2_com::Result<()> {
    let mut event_token = 0;

    // Rule Ignore: RUST011
    // Reason: WebView2 notification event registration is an FFI boundary on a Wry-owned WebView2 handle.
    unsafe {
        webview.add_NotificationReceived(
            &NotificationReceivedEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else {
                    return Ok(());
                };

                let notification = args.Notification()?;
                args.SetHandled(true)?;

                forward_web_notification(notification);

                Ok(())
            })),
            &mut event_token,
        )
    }?;

    Ok(())
}

#[cfg(target_os = "windows")]
fn forward_web_notification(notification: ICoreWebView2Notification) {
    let Some(notification_ipc) = webview2_notification_to_ipc(&notification) else {
        return;
    };

    match show_native_notification(&notification_ipc) {
        Ok(()) => report_web_notification_shown(&notification),
        Err(error) => tracing::warn!(
            error = %error,
            "failed to forward WebView2 notification to the operating system"
        ),
    }
}

#[cfg(target_os = "windows")]
fn webview2_notification_to_ipc(
    notification: &ICoreWebView2Notification,
) -> Option<NotificationIpc> {
    match NotificationIpc::new(
        read_webview2_notification_title(notification),
        read_webview2_notification_body(notification),
    ) {
        Ok(notification) => Some(notification),
        Err(error) => {
            tracing::warn!(
                error = %error,
                "ignored invalid WebView2 notification payload"
            );
            None
        }
    }
}

#[cfg(target_os = "windows")]
fn read_webview2_notification_title(notification: &ICoreWebView2Notification) -> String {
    let mut title = PWSTR::null();

    // Rule Ignore: RUST011
    // Reason: Reading a WebView2 notification string is a COM getter; ownership is handed to take_pwstr.
    if let Err(error) = unsafe { notification.Title(&mut title) } {
        tracing::warn!(error = %error, "failed to read WebView2 notification title");
        return String::new();
    }

    take_pwstr(title)
}

#[cfg(target_os = "windows")]
fn read_webview2_notification_body(notification: &ICoreWebView2Notification) -> Option<String> {
    let mut body = PWSTR::null();

    // Rule Ignore: RUST011
    // Reason: Reading a WebView2 notification string is a COM getter; ownership is handed to take_pwstr.
    if let Err(error) = unsafe { notification.Body(&mut body) } {
        tracing::warn!(error = %error, "failed to read WebView2 notification body");
        return None;
    }

    Some(take_pwstr(body))
}

#[cfg(target_os = "windows")]
fn report_web_notification_shown(notification: &ICoreWebView2Notification) {
    // Rule Ignore: RUST011
    // Reason: Reporting WebView2 notification delivery is a COM method on the received event object.
    if let Err(error) = unsafe { notification.ReportShown() } {
        tracing::warn!(
            error = %error,
            "failed to report WebView2 notification delivery"
        );
    }
}

#[cfg(target_os = "linux")]
/// Advances pending GTK events for the WebKitGTK-backed webview.
pub(super) fn pump_events() {
    if !gtk::is_initialized_main_thread() {
        return;
    }

    while gtk::events_pending() {
        gtk::main_iteration_do(false);
    }
}

#[cfg(not(target_os = "linux"))]
/// Advances platform webview events on systems that do not need a side loop.
pub(super) fn pump_events() {}

#[cfg(test)]
mod tests {
    use super::pump_events;

    #[test]
    fn pump_events_is_safe_before_webview_initialization() {
        pump_events();
    }
}
