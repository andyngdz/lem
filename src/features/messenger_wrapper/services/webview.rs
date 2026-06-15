#[cfg(test)]
mod tests {
    const NOTIFICATION_BRIDGE_SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/features/notification_bridge/dist/notification_bridge.js"
    ));

    #[test]
    fn notification_bridge_script_targets_wry_ipc_and_notification_api() {
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("window.ipc"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("bridgeIpc.postMessage"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("postMessage(JSON.stringify"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("Notification"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("requestPermission"));
        assert!(NOTIFICATION_BRIDGE_SCRIPT.contains("\"notification\""));
    }
}
