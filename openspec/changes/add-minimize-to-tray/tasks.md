## 1. Dependencies And Icon Asset

- [x] 1.1 Add `tray-icon` (`cargo add tray-icon`) and `image` (`cargo add image --no-default-features --features png`) to `Cargo.toml`, and confirm the bundled `assets/lem.png` (512×512 RGBA PNG) is present.
- [x] 1.2 Run `cargo check --workspace --all-targets --all-features` and confirm it passes with the new dependencies resolved.

## 2. Close To Background

- [x] 2.1 In `src/features/lem_wrapper/services/app.rs`, track the main `window::Id` on `LemApp` (default `None`), set from the `WindowOpened` handler.
- [x] 2.2 Add a payload-less `CloseRequested` message and a `window::close_requests()` subscription, and handle it by hiding the tracked window via `window::set_mode(window_id, window::Mode::Hidden)` (read from `self.window_id`) instead of closing the window.
- [ ] 2.3 Manually verify (`cargo run`, activate the window close control) that the window hides and the process keeps running instead of exiting; if the iced runtime force-exits on close, stop and flag the close-interception assumption before continuing.

## 3. First-Time Background Notification

- [x] 3.1 Create `src/features/lem_wrapper/services/background_notice.rs` with a typed `BackgroundNoticeError`, a pure `marker_in(data_dir)` path helper, and `notify_running_in_background_once()` that shows the "still running in the background" notice via `notify-rust` only when the `directories` data-local marker file is absent, then records the marker; declare the module in `services/mod.rs`.
- [x] 3.2 Add a `#[cfg(test)]` unit test for `marker_in` asserting the deterministic marker path join.
- [x] 3.3 Call `notify_running_in_background_once()` (best-effort, logged on error) from the `CloseRequested` handler in `app.rs`.

## 4. System Tray Icon And Menu

- [x] 4.1 Create `src/features/lem_wrapper/services/tray/` with a thread-local tray handle, a typed `TrayError`, `decode_icon()` (embed `assets/lem.png` via crate-root-anchored `include_bytes!`, decode with `image`, downscale to 64×64 RGBA, build `tray_icon::Icon::from_rgba`), and `ensure_built()` that builds the tray once with an `Open Lem` / `Quit` menu; declare the module in `services/mod.rs`.
- [x] 4.2 Add a `#[cfg(test)]` unit test asserting `decode_icon()` returns `Ok` (also validates the bundled asset decodes).
- [x] 4.3 Build the tray once from the `WebviewAttached(Ok(()))` handler in `app.rs` (after GTK init on Linux), logging and continuing on error.

## 5. Tray Actions And Event Polling

- [x] 5.1 In the tray module, add `TrayAction { Open, Quit }`, a pure `menu_action(open_id, quit_id, id)` mapper, a `tray_click_action(event)` mapper (left-click → `Open`; a `_` arm is allowed for the external non-exhaustive `TrayIconEvent`), and `poll_actions()` draining the `MenuEvent` and `TrayIconEvent` receivers.
- [x] 5.2 Add `#[cfg(test)]` unit tests for `menu_action` covering open-id, quit-id, and unknown-id mapping.
- [x] 5.3 In `app.rs`, replace the Linux-only pump tick with a cross-platform `Tick` message and subscription (16ms on Linux, 100ms elsewhere); on each tick, pump platform events and apply `tray::poll_actions()` — `Open` → batch `window::set_mode(window_id, window::Mode::Windowed)` + `gain_focus`; `Quit` → `window::close(window_id)` using the tracked window id.
- [ ] 5.4 Manually verify restore (`Open Lem` shows and focuses the window) and quit (`Quit` exits the process and removes the tray icon).

## 6. Verification

- [x] 6.1 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`; confirm all pass.
- [x] 6.2 Run `hardgate rust --scope src` and confirm it passes.
- [x] 6.3 Run `openspec validate add-minimize-to-tray --strict` and confirm it passes.
- [ ] 6.4 Manual desktop launch (outside WSL2): tray icon appears; closing hides the window and shows the background notice exactly once; `Open Lem` restores and focuses; `Quit` exits; the notice does not repeat on later hides.

> Manual GUI steps 2.3, 5.4, and 6.4 are deferred to a desktop session: they need a running display and a Linux AppIndicator/StatusNotifier provider, neither available in this headless WSL2 environment. All code, unit tests (21), the Rust hard gate, and strict OpenSpec validation passed.
>
> Follow-up fix: `run()` now sets `.exit_on_close_request(false)`; without it iced closed the window itself on the X (its default), exiting the app before the `CloseRequested` hide could take effect. This is the behavior step 2.3 verifies.
