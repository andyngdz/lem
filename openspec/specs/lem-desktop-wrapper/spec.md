# lem-desktop-wrapper Specification

## Purpose
TBD - created by archiving change add-lem-webview. Update Purpose after archive.
## Requirements
### Requirement: Lem webview shell
The system SHALL launch a native desktop window titled `Lem` and load `https://www.facebook.com/messages` inside an embedded webview.

#### Scenario: App launch opens Lem
- **WHEN** the user starts the desktop app
- **THEN** the app displays a native resizable window titled `Lem`
- **AND** the embedded webview loads `https://www.facebook.com/messages`

#### Scenario: Window resize preserves webview coverage
- **WHEN** the user resizes the desktop window
- **THEN** the embedded Lem webview fills the available window area

### Requirement: Persistent session
The system SHALL use a persistent webview profile directory so login and browser session data remain available after restarting the app.

#### Scenario: Session remains after restart
- **WHEN** the user logs into the embedded web app, closes the app, and starts the app again
- **THEN** the webview reuses the saved profile data for the session

### Requirement: Native notification forwarding
The system SHALL forward web notifications from the embedded page to native operating-system notifications while the app process is running.

#### Scenario: Web notification becomes native notification
- **WHEN** the embedded page creates a web `Notification`
- **THEN** the app sends a native OS notification with the notification title and body

#### Scenario: Notification works while minimized
- **WHEN** the app is minimized and the embedded page receives a message that creates a web notification
- **THEN** the operating system displays the corresponding native notification

### Requirement: Notification permission bridge
The system SHALL make the embedded page's standard notification permission flow resolve as granted inside the app and SHALL avoid duplicate default browser notifications for bridged notifications.

#### Scenario: Page requests notification permission
- **WHEN** the embedded page calls `Notification.requestPermission()`
- **THEN** the promise resolves with `granted`

#### Scenario: Page checks notification permission
- **WHEN** the embedded page reads `Notification.permission`
- **THEN** the value is `granted`

### Requirement: Platform prerequisites and failure visibility
The system SHALL support Windows, macOS, and Linux X11/XWayland desktop sessions and SHALL expose an actionable startup error if the webview cannot be attached.

#### Scenario: Webview attachment fails
- **WHEN** the native webview cannot be created because required platform support is missing
- **THEN** the app displays a startup error instead of silently showing a blank window

#### Scenario: Linux desktop prerequisites are present
- **WHEN** the app runs on Linux with required WebKitGTK libraries in an X11 or XWayland session
- **THEN** the app launches the Lem webview

### Requirement: App chrome and layout
The system SHALL present the embedded page without the Facebook top bar, SHALL default to a narrow window suited to the page's responsive layout, and SHALL hide webview scrollbars while keeping content scrollable. The top bar SHALL be removed without depending on Facebook's DOM markup.

#### Scenario: App launch hides the Facebook top bar
- **WHEN** the app launches and the embedded webview loads the Facebook Messages page
- **THEN** the Facebook top bar (logo, search, and account controls) is not visible
- **AND** the bar is removed by offsetting the webview bounds rather than editing Facebook's DOM

#### Scenario: Default window opens narrow
- **WHEN** the user starts the app with no previously saved window size
- **THEN** the window opens at a narrow width suited to the embedded page's responsive layout

#### Scenario: Scrollbars are hidden but content scrolls
- **WHEN** the embedded page content overflows the webview viewport
- **THEN** no scrollbar is rendered
- **AND** the user can still scroll the content

### Requirement: Link and popup routing
The system SHALL open external HTTP(S) links from the embedded page in the operating system's default browser, while keeping Facebook and Messenger navigation and popups inside the embedded webview session.

#### Scenario: External chat link opens in the default browser
- **WHEN** the user activates a non-Facebook and non-Messenger HTTP(S) link in the embedded page
- **THEN** Lem opens the link in the operating system's default browser
- **AND** the embedded webview does not navigate away from the current Messenger session

#### Scenario: Facebook outbound redirect opens the target link
- **WHEN** the user activates a Facebook or Messenger outbound redirect link with an HTTP(S) target URL
- **THEN** Lem opens the decoded target URL in the operating system's default browser
- **AND** the embedded webview does not navigate to the redirect page

#### Scenario: Messenger popup stays in Lem
- **WHEN** the embedded page requests a Facebook or Messenger popup, such as a call window
- **THEN** Lem allows the popup to open inside the embedded webview context
- **AND** the popup reuses the embedded Facebook session

### Requirement: System tray presence
The system SHALL display a system-tray icon, using the bundled application icon, after the user first closes Lem into the background, and the icon SHALL expose a menu with an `Open Lem` action, a `Sign out` action, and a `Quit` action.

#### Scenario: Tray icon appears after closing to background
- **WHEN** the user activates the window close control
- **THEN** a tray icon using the bundled application icon is shown in the system tray/notification area
- **AND** the icon remains present while the app process runs

#### Scenario: Tray menu exposes open, sign out, and quit
- **WHEN** the user opens the tray icon's menu
- **THEN** the menu shows an `Open Lem` action, a `Sign out` action, and a `Quit` action

### Requirement: Close to background
The system SHALL treat the window close control as a request to hide the window and keep the process running, rather than exiting, while the tray icon remains active. The system SHALL show a native operating-system notification stating the app is still running in the background the first time the window is closed into the background for the `dev.andyng.lem` app data directory, and SHALL stay silent on later close-to-background requests across future app launches.

#### Scenario: Close hides instead of quitting
- **WHEN** the user activates the window close control
- **THEN** the window is hidden from view
- **AND** the app process keeps running with the tray icon still present
- **AND** notification forwarding from the embedded page continues while the window is hidden

#### Scenario: Background notice is shown only on first close to background
- **WHEN** the user activates the window close control and the background notice has not been shown for the current app data directory
- **THEN** the operating system displays a notification stating that Lem is still running in the background

#### Scenario: Background notice is not repeated after it has been recorded
- **GIVEN** the background notice has already been shown and recorded for the current app data directory
- **WHEN** the user starts Lem and activates the window close control
- **THEN** no additional background-running notification is displayed

### Requirement: Restore from tray
The system SHALL show and focus the window when the user selects the tray `Open Lem` action, whether the window is currently hidden or already visible.

#### Scenario: Reopen from the tray menu
- **WHEN** the window is hidden and the user selects `Open Lem` from the tray menu
- **THEN** the window is shown again and receives focus
- **AND** the embedded session continues without reloading

### Requirement: Sign out from tray
The system SHALL clear the Lem webview's browsing data and show the logged-out entry point when the user selects the tray `Sign out` action.

#### Scenario: Sign out clears webview session
- **WHEN** the user selects `Sign out` from the tray menu
- **THEN** Lem clears the webview cookies and storage for the saved profile
- **AND** the window is shown and receives focus
- **AND** the embedded webview navigates to `https://www.facebook.com/messages`

### Requirement: Quit from tray
The system SHALL fully exit the app and remove the tray icon when the user selects the tray `Quit` action.

#### Scenario: Quit exits the process
- **WHEN** the user selects `Quit` from the tray menu
- **THEN** the app process exits
- **AND** the tray icon is removed from the system tray
