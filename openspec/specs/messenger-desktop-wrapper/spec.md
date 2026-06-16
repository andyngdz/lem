# messenger-desktop-wrapper Specification

## Purpose
TBD - created by archiving change add-messenger-webview. Update Purpose after archive.
## Requirements
### Requirement: Messenger webview shell
The system SHALL launch a native desktop window titled `Messenger` and load `https://www.facebook.com/messages` inside an embedded webview.

#### Scenario: App launch opens Messenger
- **WHEN** the user starts the desktop app
- **THEN** the app displays a native resizable window titled `Messenger`
- **AND** the embedded webview loads `https://www.facebook.com/messages`

#### Scenario: Window resize preserves webview coverage
- **WHEN** the user resizes the desktop window
- **THEN** the embedded Messenger webview fills the available window area

### Requirement: Persistent Messenger session
The system SHALL use a persistent webview profile directory so Messenger login and browser session data remain available after restarting the app.

#### Scenario: Session remains after restart
- **WHEN** the user logs into Messenger, closes the app, and starts the app again
- **THEN** the webview reuses the saved profile data for the Messenger session

### Requirement: Native notification forwarding
The system SHALL forward Messenger web notifications to native operating-system notifications while the app process is running.

#### Scenario: Web notification becomes native notification
- **WHEN** the Messenger page creates a web `Notification`
- **THEN** the app sends a native OS notification with the notification title and body

#### Scenario: Notification works while minimized
- **WHEN** the app is minimized and Messenger receives a message that creates a web notification
- **THEN** the operating system displays the corresponding native notification

### Requirement: Notification permission bridge
The system SHALL make the embedded page's standard notification permission flow resolve as granted inside the app and SHALL avoid duplicate default browser notifications for bridged notifications.

#### Scenario: Page requests notification permission
- **WHEN** the Messenger page calls `Notification.requestPermission()`
- **THEN** the promise resolves with `granted`

#### Scenario: Page checks notification permission
- **WHEN** the Messenger page reads `Notification.permission`
- **THEN** the value is `granted`

### Requirement: Platform prerequisites and failure visibility
The system SHALL support Windows, macOS, and Linux X11/XWayland desktop sessions and SHALL expose an actionable startup error if the webview cannot be attached.

#### Scenario: Webview attachment fails
- **WHEN** the native webview cannot be created because required platform support is missing
- **THEN** the app displays a startup error instead of silently showing a blank window

#### Scenario: Linux desktop prerequisites are present
- **WHEN** the app runs on Linux with required WebKitGTK libraries in an X11 or XWayland session
- **THEN** the app launches the Messenger webview

### Requirement: Messenger chrome and layout
The system SHALL present Messenger without the Facebook top bar, SHALL default to a narrow window suited to Messenger's responsive layout, and SHALL hide webview scrollbars while keeping content scrollable. The top bar SHALL be removed without depending on Facebook's DOM markup.

#### Scenario: App launch hides the Facebook top bar
- **WHEN** the app launches and the embedded webview loads Messenger
- **THEN** the Facebook top bar (logo, search, and account controls) is not visible
- **AND** the bar is removed by offsetting the webview bounds rather than editing Facebook's DOM

#### Scenario: Default window opens narrow
- **WHEN** the user starts the app with no previously saved window size
- **THEN** the window opens at a narrow width suited to Messenger's responsive layout

#### Scenario: Scrollbars are hidden but content scrolls
- **WHEN** Messenger content overflows the webview viewport
- **THEN** no scrollbar is rendered
- **AND** the user can still scroll the content

