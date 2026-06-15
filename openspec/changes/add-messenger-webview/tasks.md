## 1. Project Setup

- [x] 1.1 Add iced, wry, notify-rust, serde, serde_json, directories, thiserror, tracing, and tracing-subscriber dependencies to `Cargo.toml`.
- [x] 1.2 Add Linux-only GTK dependency configuration needed by the wry Linux integration.
- [x] 1.3 Replace the hello-world binary with `src/lib.rs`, a `src/features/messenger_wrapper/` feature boundary, and a wiring-only `src/main.rs`.

## 2. IPC And Notification Bridge

- [ ] 2.1 Implement typed IPC parsing for notification messages in `src/features/messenger_wrapper/domain.rs`.
- [ ] 2.2 Add unit tests for valid notification IPC, invalid JSON, unknown message type, and empty-title rejection.
- [ ] 2.3 Implement native notification mapping and display ownership in `src/features/messenger_wrapper/services/notifications.rs`.
- [ ] 2.4 Add non-displaying unit tests for notification mapping behavior.
- [ ] 2.5 Add a `src/features/notification_bridge/` TypeScript bridge feature and compiled `dist/notification_bridge.js` to override the embedded page's Notification API and send notification IPC messages.

## 3. Webview And Iced Integration

- [ ] 3.1 Implement persistent webview context creation under the app data directory.
- [ ] 3.2 Attach a wry webview to the iced native window and load `https://www.facebook.com/messages`.
- [ ] 3.3 Inject the notification bridge script and wire the wry IPC handler to native notifications.
- [ ] 3.4 Handle window resize so the webview continues to fill the app window.
- [ ] 3.5 Add Linux X11/XWayland event pumping needed for the embedded webview.
- [ ] 3.6 Display an actionable startup error in the iced view if webview attachment fails.

## 4. Verification

- [ ] 4.1 Run `rtk cargo fmt --all -- --check` and confirm it passes.
- [ ] 4.2 Run `rtk cargo check --workspace --all-targets --all-features` and confirm it passes on a desktop OS with required webview system libraries installed.
- [ ] 4.3 Run `rtk cargo clippy --workspace --all-targets --all-features -- -D warnings` and confirm it passes.
- [ ] 4.4 Run `rtk cargo test --workspace --all-features` and confirm it passes.
- [ ] 4.5 Run `rtk hardgate rust --scope src` and any gates reported by `rtk hardgate changed --repo /home/andy/Projects/messenger-desktop-app`.
- [ ] 4.6 Manually launch the app, verify Messenger loads, verify login persists after restart, and verify `new Notification("Messenger test", { body: "Native bridge" })` produces a native OS notification.
