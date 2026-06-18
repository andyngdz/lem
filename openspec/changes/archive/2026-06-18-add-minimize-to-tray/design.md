## Context

Lem is an iced 0.14 desktop shell that embeds a wry webview of Facebook Messages and forwards web notifications to the OS (`src/features/lem_wrapper/`). The iced runtime exits when its only window closes, so clicking the window close control terminates the process and ends notification forwarding. The app already keeps UI-thread state in thread-locals (the webview runtime), initializes GTK on Linux during webview attach, and runs a Linux-only ~16ms tick that pumps GTK events. This change adds background-running behavior and a system tray on top of that existing shell.

## Goals / Non-Goals

**Goals:**

- Keep the process running when the window is closed, with the embedded session and notification forwarding still active.
- Show a persistent cross-platform tray icon with `Open Lem` and `Quit` actions after the user first closes Lem into the background.
- Tell the user once per installation/app-data directory that the app is still running in the background when they first close it to the tray.
- Let the user restore the window from the tray and fully exit only on explicit `Quit`.

**Non-Goals:**

- Auto-start on login, unread badges/badge counts on the tray icon, or balloon action buttons.
- A preferences toggle to disable background running.
- A macOS template/monochrome tray-icon variant in v1.

## Decisions

1. **Hide, do not close, on the window close control.** Intercept `iced::window::close_requests()` and switch the window to `window::Mode::Hidden` instead of calling `window::close`. The window keeps existing, so the iced runtime and its subscriptions (including the tray-polling tick) stay alive.
   - Alternative considered: the iced `daemon` multi-window API. Rejected as heavier than needed for a single-window app.

2. **System tray via the `tray-icon` crate, owned in a thread-local, built on first close.** Store the `TrayIcon` plus its menu item ids in a thread-local (mirroring the existing webview runtime). Build it once from the close-request handler before hiding the window, which runs after the webview has initialized GTK on Linux.
   - Alternative considered: a dedicated tray event-loop thread. Rejected because `tray-icon` is UI-thread/GTK-bound and would fight iced's main-thread ownership.

3. **Poll tray and menu events on a cross-platform tick.** Replace the Linux-only pump tick with an all-platform `Tick` (16ms on Linux to preserve the GTK pump cadence, 100ms elsewhere) that drains `MenuEvent` and `TrayIconEvent` receivers and maps them to restore/quit tasks.
   - Alternative considered: an iced stream/recipe subscription wrapping the tray channels. Rejected as more machinery than draining the channels on the tick the app already needs.

4. **First-time background notice via `notify-rust`, gated by a marker file.** Reuse the existing `notify-rust` dependency to show "Lem is still running in the background" and record a marker file in the `dev.andyng.lem` `directories` `data_local_dir()` so the notice fires only on the first successful close-to-tray notification, persisting across restarts. Native notifications use the same `dev.andyng.lem` app id.
   - Alternative considered: an in-memory per-run flag. Rejected because the user does not want the notice to reappear after restarting Lem.

5. **Bundle and decode the tray icon from `assets/lem.png`.** Embed the icon with `include_bytes!` anchored to the crate root, decode it to RGBA with the `image` crate (`png` feature only), downscale to 64×64 for crisp cross-platform rendering, and build `tray_icon::Icon::from_rgba`.
   - Alternative considered: `tray_icon::Icon::from_path`. Rejected because it depends on `tray-icon` feature flags and a runtime file path; embedding is deterministic.

6. **Quit by closing the single window.** Tray `Quit` issues `window::close` on the tracked window id; with no remaining windows the iced runtime exits and the tray icon is dropped.

## Risks / Trade-offs

- iced 0.14 must not auto-close the window on the close control for close-to-hide to work. This is verified first during implementation; if the runtime force-exits, the approach needs revisiting before the rest of the change proceeds.
- Linux tray rendering depends on an AppIndicator/StatusNotifier provider being installed, and under GNOME on an extension. If tray creation fails on close, Lem logs the failure and keeps the main window visible instead of hiding it without a restore path.
- On macOS, left-clicking the tray icon typically opens the menu rather than toggling the window, so `Open Lem` is the reliable restore path.
- The cross-platform 16ms/100ms tick adds a small constant CPU cost on non-Linux platforms that previously ran purely event-driven; accepted as negligible for a desktop chat app.
- Desktop notification visibility can still be affected by OS-level focus/do-not-disturb settings; the marker is written only after the notification API call succeeds, and notification API failures are logged without blocking close-to-tray.
