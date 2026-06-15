## Context

The repository is a minimal Rust 2024 binary with no application logic beyond `println!("Hello, world!")`. The requested product is intentionally small: a native desktop app that wraps Facebook Messenger at `https://www.facebook.com/messages`, using iced for the desktop shell and ensuring notifications appear through the host operating system while the app is running or minimized.

## Goals / Non-Goals

**Goals:**

- Launch a resizable native desktop window titled `Messenger`.
- Embed the Messenger website in a webview that fills the window.
- Persist the webview profile so the user does not have to log in every app launch.
- Convert in-page `Notification` calls into native desktop notifications while the app is open or minimized.
- Keep the implementation small, testable, and focused on the wrapper behavior.

**Non-Goals:**

- Notifications after the app has exited.
- A custom Messenger client, custom chat UI, scraping, or Messenger API integration.
- Native Linux Wayland support in v1.
- App packaging, auto-update, tray behavior, badges, or store distribution.

## Decisions

1. Use iced for lifecycle and window ownership, with wry for the embedded webview.
   - Rationale: iced satisfies the requested desktop framework while wry provides the browser/webview primitive iced does not include.
   - Alternative considered: use tao/wry directly. This would simplify raw webview integration but would not satisfy the iced requirement.

2. Store the wry webview and context in thread-local state.
   - Rationale: wry webview types are UI-thread-bound, and iced callbacks can attach the native webview after the window exists.
   - Alternative considered: store the webview in regular iced state. That risks Send/lifetime constraints and makes platform-specific ownership harder.

3. Bridge web notifications by injecting a small JavaScript replacement for `window.Notification`.
   - Rationale: Messenger relies on browser notifications, and an embedded webview cannot be assumed to surface them consistently across platforms.
   - Alternative considered: rely on the webview's default notification behavior. That would be smaller but does not meet the notification reliability requirement.

4. Use notify-rust for native notifications and keep notification content minimal.
   - Rationale: it provides a focused cross-platform API and avoids hand-written OS-specific notification code.
   - Alternative considered: implement platform-specific notification adapters first. That adds unnecessary complexity for v1.

5. Support Linux through X11/XWayland for v1.
   - Rationale: the iced+wry raw-window path is straightforward on Windows/macOS and practical on Linux X11/XWayland; native Wayland support requires a different Linux integration path.
   - Alternative considered: require native Wayland support now. That would expand scope and likely reduce iced ownership of the windowing layer.

## Risks / Trade-offs

- Webview/browser differences can affect Messenger login, cookies, or permission prompts. Mitigation: use a persistent webview context and manually verify login persistence on each target OS.
- JavaScript notification bridging can break if Messenger changes how it calls the Notification API. Mitigation: keep the bridge limited to the standard `Notification` constructor and `requestPermission` surface, and add a manual console verification command.
- Linux desktop dependencies are external to Cargo. Mitigation: document WebKitGTK prerequisites and require real desktop verification outside WSL2.
- The bridge can only notify while the process is running. Mitigation: keep after-exit notifications explicitly out of scope.

## Migration Plan

No data migration is required. Implementation replaces the default hello-world binary with the desktop wrapper and creates the webview profile directory on first launch.

## Open Questions

None. The approved defaults are cross-platform support, native notifications while running/minimized, and Linux X11/XWayland support for v1.
