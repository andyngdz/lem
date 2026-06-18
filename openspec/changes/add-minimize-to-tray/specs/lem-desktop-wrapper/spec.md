## ADDED Requirements

### Requirement: System tray presence
The system SHALL display a system-tray icon, using the bundled application icon, after the user first closes Lem into the background, and the icon SHALL expose a menu with an `Open Lem` action and a `Quit` action.

#### Scenario: Tray icon appears after closing to background
- **WHEN** the user activates the window close control
- **THEN** a tray icon using the bundled application icon is shown in the system tray/notification area
- **AND** the icon remains present while the app process runs

#### Scenario: Tray menu exposes open and quit
- **WHEN** the user opens the tray icon's menu
- **THEN** the menu shows an `Open Lem` action and a `Quit` action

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

### Requirement: Quit from tray
The system SHALL fully exit the app and remove the tray icon when the user selects the tray `Quit` action.

#### Scenario: Quit exits the process
- **WHEN** the user selects `Quit` from the tray menu
- **THEN** the app process exits
- **AND** the tray icon is removed from the system tray
