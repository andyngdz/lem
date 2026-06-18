## Why

Lem exits as soon as its window is closed, so it stops forwarding notifications the moment the user clicks the close button. A messaging wrapper is expected to keep running quietly and stay reachable from a small tray icon, the way other desktop chat apps behave. This change keeps the process alive in the background and gives the user an explicit way to restore or quit it.

## What Changes

- Add a cross-platform system-tray icon (bundled `assets/lem.png`) when the user first closes Lem into the background, with a menu offering `Open Lem` and `Quit`.
- Intercept the window close control so it hides the window and keeps the process running instead of exiting.
- Show a native OS notification ("Lem is still running in the background") the first time the window is closed into the background, then persist that it was shown so future app launches stay silent.
- Restore and focus the window from the tray; make tray `Quit` the explicit full-exit path.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `lem-desktop-wrapper`: Adds system-tray presence, close-to-background, restore-from-tray, and quit-from-tray requirements.

## Impact

- Affected files: `Cargo.toml` (add `tray-icon`, `image`), bundled `assets/lem.png`, `src/features/lem_wrapper/services/app.rs` (close interception, cross-platform tick, restore/quit wiring, tracked window id), new `src/features/lem_wrapper/services/tray/` module and `src/features/lem_wrapper/services/background_notice.rs`, and `src/features/lem_wrapper/services/mod.rs`.
- New runtime dependencies: `tray-icon` (system tray icon + menu) and `image` (PNG decode, `png` feature only). Reuses existing `notify-rust`, `directories`, and `thiserror`.
- App identity for persisted app data and native notification sender identity is `dev.andyng.lem`.
- Linux runtime additionally requires an AppIndicator/StatusNotifier provider for the tray icon to render; under GNOME the user needs the AppIndicator extension.
- Behavior change: closing the window no longer exits the app; it creates the tray icon, hides the window, and keeps Lem running. Tray `Quit` becomes the explicit exit path.
