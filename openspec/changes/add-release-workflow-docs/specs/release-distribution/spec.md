## ADDED Requirements

### Requirement: Multi-platform package configuration
The system SHALL define release packaging configuration for installable Lem desktop packages on Windows, macOS, and Linux without requiring signing credentials.

#### Scenario: Package config declares platform artifacts
- **WHEN** an implementation inspects the release packaging configuration
- **THEN** it includes a Windows NSIS installer target
- **AND** it includes macOS app bundle and DMG targets
- **AND** it includes Linux AppImage and deb targets
- **AND** it uses the bundled Lem icon

### Requirement: Tag-triggered GitHub Release workflow
The system SHALL publish release packages through GitHub Actions when a version tag is pushed, and SHALL prevent publishing when the tag version does not match the Rust package version.

#### Scenario: Version tag publishes packages
- **WHEN** a `v*` version tag matching the `Cargo.toml` package version is pushed
- **THEN** the release workflow builds Lem packages on Windows, macOS, and Linux runners
- **AND** it uploads generated packages to the GitHub Release for that tag

#### Scenario: Version mismatch blocks release
- **WHEN** a `v*` version tag does not match the `Cargo.toml` package version
- **THEN** the release workflow fails before publishing release artifacts

### Requirement: User and contributor release documentation
The system SHALL include root documentation for Lem's purpose, release usage, unsigned package limitations, and unofficial relationship to Facebook/Meta.

#### Scenario: README explains app and affiliation
- **WHEN** a user reads the root README
- **THEN** it describes Lem as a small desktop wrapper for Facebook Messages
- **AND** it states that Lem is not official Facebook or Meta software
- **AND** it states that Lem is not affiliated with, endorsed by, or supported by Facebook/Meta

#### Scenario: README explains release usage and limitations
- **WHEN** a contributor reads the root README
- **THEN** it documents contributor build and check commands
- **AND** it documents release tag usage
- **AND** it states that release tags must match the version in `Cargo.toml`
- **AND** it warns that unsigned Windows and macOS packages can trigger OS trust warnings
- **AND** it states that auto-update and start-on-login are planned follow-up work, not current behavior
