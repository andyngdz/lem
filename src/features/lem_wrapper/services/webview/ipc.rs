use wry::http::Request;

use super::super::super::domain::{IpcMessage, parse_ipc_message};
use super::super::notifications::{NativeNotificationError, show_native_notification};

/// JavaScript injected before the web app loads to bridge web notifications.
pub(super) const NOTIFICATION_BRIDGE_SCRIPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/features/notification_bridge/dist/notification_bridge.js"
));

/// Returns the JavaScript injected before the web app loads.
pub(super) fn initialization_script() -> String {
    NOTIFICATION_BRIDGE_SCRIPT.to_owned()
}

/// Handles an IPC request emitted by the injected notification bridge.
pub(super) fn handle_request(request: Request<String>) {
    match parse_ipc_message(request.body()) {
        Ok(IpcMessage::Notification(notification)) => {
            if let Err(error) = show_native_notification(&notification) {
                log_notification_error(error);
            }
        }
        Err(error) => {
            tracing::warn!(
                error = %error,
                "ignored invalid Lem webview IPC message"
            );
        }
    }
}

fn log_notification_error(error: NativeNotificationError) {
    tracing::warn!(
        error = %error,
        "failed to forward bridged web notification to the operating system"
    );
}

#[cfg(test)]
mod tests {
    use super::{NOTIFICATION_BRIDGE_SCRIPT, initialization_script};

    #[test]
    fn notification_bridge_script_targets_wry_ipc_and_notification_api() {
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("window.ipc"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("bridgeIpc.postMessage"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("postMessage(JSON.stringify"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("Notification"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("requestPermission"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("ServiceWorkerRegistration"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("showNotification"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("\"notification\""));
    }

    #[test]
    fn initialization_script_returns_notification_bridge() {
        let script = initialization_script();

        assert!(script.contains("installLemNotificationBridge"));
    }
}
