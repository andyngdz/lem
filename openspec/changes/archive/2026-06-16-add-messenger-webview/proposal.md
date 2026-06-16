## Why

The project currently contains only the default Rust binary, so there is no desktop Messenger experience yet. This change creates a small native desktop wrapper for Facebook Messenger that keeps the Messenger web app loaded and forwards web notifications into the operating system while the app is running.

## What Changes

- Add an iced-managed desktop window that embeds `https://www.facebook.com/messages`.
- Add a persistent webview profile so Messenger login/session state survives app restarts.
- Add a TypeScript-authored notification bridge that compiles to the JavaScript injected into the webview and converts Messenger web notifications into native OS notifications while the app is open or minimized.
- Hide the Facebook top bar by offsetting the webview bounds upward (a DOM-independent native crop), default to a narrow window suited to Messenger's responsive layout, and hide webview scrollbars while keeping content scrollable.
- Add focused Rust tests for IPC parsing, notification mapping, bridge script inclusion, the top-bar crop bounds, and the default window size, plus TypeScript typechecking for the bridge source.
- Add cross-platform desktop dependencies with Linux X11/XWayland support and documented WebKitGTK prerequisites.

## Capabilities

### New Capabilities

- `messenger-desktop-wrapper`: Desktop Messenger webview shell, persistent session storage, and native notification forwarding while the app runs.

### Modified Capabilities

- None.

## Impact

- Affected files: `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, `tsconfig.bridge.json`, `src/main.rs`, `src/lib.rs`, and new feature modules under `src/features/messenger_wrapper/` and `src/features/notification_bridge/`.
- New runtime dependencies: iced for window lifecycle, wry for the webview, notify-rust for OS notifications, serde/serde_json for IPC parsing, directories for profile storage, thiserror for typed errors, and tracing/tracing-subscriber for logging.
- New development dependency: TypeScript for the webview notification bridge source.
- Linux runtime requires desktop WebKitGTK libraries and v1 targets X11/XWayland rather than native Wayland.
