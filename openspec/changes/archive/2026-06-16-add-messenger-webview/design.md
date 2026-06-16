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

2. Keep wrapper code in a `src/features/messenger_wrapper/` feature boundary with `domain.rs` and `services/` lanes.
   - Rationale: the app is a single product feature, and grouping IPC/domain types with app shell, webview, notification mapping, and the injected bridge under one feature keeps ownership clear while `main.rs` and `lib.rs` remain wiring only.
   - Alternative considered: keep root-level `app.rs`, `webview.rs`, `ipc.rs`, and `notification.rs`. That mirrors the original task names but organizes by technical file type instead of feature ownership.

3. Store the wry webview and context in thread-local state.
   - Rationale: wry webview types are UI-thread-bound, and iced callbacks can attach the native webview after the window exists.
   - Alternative considered: store the webview in regular iced state. That risks Send/lifetime constraints and makes platform-specific ownership harder.

4. Bridge web notifications with a TypeScript-authored replacement for `window.Notification`, compiled to the JavaScript injected by wry.
   - Rationale: Messenger relies on browser notifications, and an embedded webview cannot be assumed to surface them consistently across platforms.
   - Alternative considered: hand-write the injected JavaScript. That avoids Node tooling but leaves the bridge less typechecked even though the source is owned by this project.

5. Keep the notification bridge source in its own `src/features/notification_bridge/` feature boundary.
   - Rationale: the browser Notification API override is a distinct browser-side feature with TypeScript contracts and build verification, while `src/features/messenger_wrapper/` owns the native window/webview integration and includes the compiled artifact.
   - Alternative considered: keep the TypeScript bridge inside `messenger_wrapper/services/`. That couples browser-side bridge ownership to the native wrapper service lane and makes the feature boundary less clear.

6. Use notify-rust for native notifications and keep notification content minimal.
   - Rationale: it provides a focused cross-platform API and avoids hand-written OS-specific notification code.
   - Alternative considered: implement platform-specific notification adapters first. That adds unnecessary complexity for v1.

7. Support Linux through X11/XWayland for v1.
   - Rationale: the iced+wry raw-window path is straightforward on Windows/macOS and practical on Linux X11/XWayland; native Wayland support requires a different Linux integration path.
   - Alternative considered: require native Wayland support now. That would expand scope and likely reduce iced ownership of the windowing layer.

8. Hide the Facebook top bar by cropping the webview at the window level instead of manipulating Facebook's DOM.
   - Rationale: the visible bar on the Messenger page is built from elements that resist DOM hiding (zero-size wrappers, React re-renders that wipe inline edits) and depend on brittle aria-labels. Offsetting the webview bounds upward by the bar height clips it off the top edge regardless of Facebook's markup, and the bounds are re-asserted after construction so the bar does not flash before the crop applies.
   - Alternative considered: inject CSS/JS to hide the bar by selector. Rejected because the selectors are unstable and Facebook re-renders defeat manual hiding.

9. Default to a narrow window and hide scrollbars via injected CSS in the existing notification bridge.
   - Rationale: a narrow default width triggers Messenger's responsive layout without a mobile user agent (Facebook degrades or blocks mobile-UA web sessions), and a small `::-webkit-scrollbar`/`scrollbar-width` rule hides scrollbars while keeping scrolling functional. The rule rides in the already-injected bridge to avoid a second injection path.
   - Alternative considered: a mobile user agent for a true mobile layout. Rejected because Facebook stops or degrades mobile web Messenger.

## Risks / Trade-offs

- Webview/browser differences can affect Messenger login, cookies, or permission prompts. Mitigation: use a persistent webview context and manually verify login persistence on each target OS.
- Notification bridging can break if Messenger changes how it calls the Notification API. Mitigation: keep the TypeScript bridge limited to the standard `Notification` constructor and `requestPermission` surface, compile it to the injected JavaScript artifact, and add a manual console verification command.
- Linux desktop dependencies are external to Cargo. Mitigation: document WebKitGTK prerequisites and require real desktop verification outside WSL2.
- The bridge can only notify while the process is running. Mitigation: keep after-exit notifications explicitly out of scope.
- The top-bar crop height is a fixed offset tied to Facebook's current bar height; a Facebook layout change can over- or under-crop. Mitigation: keep the crop height in one named constant and re-measure if the bar height changes.

## Migration Plan

No data migration is required. Implementation replaces the default hello-world binary with the desktop wrapper and creates the webview profile directory on first launch.

## Open Questions

None. The approved defaults are cross-platform support, native notifications while running/minimized, and Linux X11/XWayland support for v1.
