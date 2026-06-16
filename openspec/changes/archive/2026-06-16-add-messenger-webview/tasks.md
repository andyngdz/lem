## 1. Project Setup

- [x] 1.1 Add iced, wry, notify-rust, serde, serde_json, directories, thiserror, tracing, and tracing-subscriber dependencies to `Cargo.toml`.
- [x] 1.2 Add Linux-only GTK dependency configuration needed by the wry Linux integration.
- [x] 1.3 Replace the hello-world binary with `src/lib.rs`, a `src/features/messenger_wrapper/` feature boundary, and a wiring-only `src/main.rs`.

## 2. IPC And Notification Bridge

- [x] 2.1 Implement typed IPC parsing for notification messages in `src/features/messenger_wrapper/domain.rs`.
- [x] 2.2 Add unit tests for valid notification IPC, invalid JSON, unknown message type, and empty-title rejection.
- [x] 2.3 Implement native notification mapping and display ownership in `src/features/messenger_wrapper/services/notifications.rs`.
- [x] 2.4 Add non-displaying unit tests for notification mapping behavior.
- [x] 2.5 Add a `src/features/notification_bridge/` TypeScript bridge feature and compiled `dist/notification_bridge.js` to override the embedded page's Notification API and send notification IPC messages.

## 3. Webview And Iced Integration

- [x] 3.1 Implement persistent webview context creation under the app data directory.
- [x] 3.2 Attach a wry webview to the iced native window and load `https://www.facebook.com/messages`.
- [x] 3.3 Inject the notification bridge script and wire the wry IPC handler to native notifications.
- [x] 3.4 Handle window resize so the webview continues to fill the app window.
- [x] 3.5 Add Linux X11/XWayland event pumping needed for the embedded webview.
- [x] 3.6 Display an actionable startup error in the iced view if webview attachment fails.

## 4. Verification

- [x] 4.1 Run `rtk cargo fmt --all -- --check` and confirm it passes.
- [x] 4.2 Run `rtk cargo check --workspace --all-targets --all-features` and confirm it passes on a desktop OS with required webview system libraries installed.
- [x] 4.3 Run `rtk cargo clippy --workspace --all-targets --all-features -- -D warnings` and confirm it passes.
- [x] 4.4 Run `rtk cargo test --workspace --all-features` and confirm it passes.
- [x] 4.5 Run `rtk hardgate rust --scope src` and any gates reported by `rtk hardgate changed --repo /home/andy/Projects/messenger-desktop-app`.
- [x] 4.6 Manually launch the app, verify Messenger loads, verify login persists after restart, and verify `new Notification("Messenger test", { body: "Native bridge" })` produces a native OS notification.

## 5. Messenger Chrome And Layout

- [x] 5.1 Hide the Facebook top bar by offsetting the webview bounds upward by the bar height in `services/webview/bounds.rs`, and re-assert the bounds after construction to avoid a startup flash, with unit tests for the crop offset and clamped dimensions.
- [x] 5.2 Default the app window to a narrow width suited to Messenger's responsive layout in `services/app.rs`, with a unit test asserting the default size.
- [x] 5.3 Hide webview scrollbars while keeping content scrollable via CSS injected by the notification bridge.
- [x] 5.4 Manually launch the app and verify the Facebook top bar is hidden with no startup flash, the window opens narrow, and content scrolls without visible scrollbars.
