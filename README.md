# Lem

Lem is a small desktop wrapper for Facebook Messages. It opens
`https://www.facebook.com/messages` in a native desktop window, keeps the web
session in a local webview profile, forwards web notifications to native OS
notifications, and can keep running from the system tray.

![Lem showing the Facebook Messages chat list](screenshots/Lem.png)

## Unofficial App

Lem is not official Facebook or Meta software. It is not affiliated with,
endorsed by, or supported by Facebook or Meta. It is just a lightweight wrapper
around the public Facebook Messages web experience.

## Install

Download the recommended package for your operating system from the
[latest GitHub Release](https://github.com/andyngdz/lem/releases/latest), or
browse [all releases](https://github.com/andyngdz/lem/releases):

- Windows: use the NSIS `.exe` installer.
- macOS: use the `.dmg` for normal installs, or the `.app` package when you
  want the unpacked app bundle.
- Linux: use the `.AppImage` for a portable app, or the `.deb` package for
  Debian/Ubuntu-style package management.

The current packages are unsigned. Windows SmartScreen and macOS Gatekeeper may
warn before opening the app. Signing and notarization can be added later when
trusted signing credentials are available.

## Local Development

Install Node dependencies:

```bash
npm ci
```

Check and build the injected notification bridge:

```bash
npm run check:bridge
npm run build:bridge
```

Check and test the Rust app:

```bash
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-features
```

Run Lem locally:

```bash
cargo run
```

Linux development requires the native GTK/WebKitGTK libraries used by `wry` and
the app indicator libraries used by the tray icon.

## Release

Releases are created from Git tags that start with `v`.

1. Update `Cargo.toml` to the release version.
2. Commit the version change.
3. Create and push a matching tag:

```bash
git tag v0.1.1
git push origin v0.1.1
```

The tag version must match the `Cargo.toml` package version. For example,
`v0.1.1` requires `version = "0.1.1"`.

Pushing a matching tag runs the `Release` GitHub Actions workflow. The workflow
checks and builds the TypeScript notification bridge, builds release packages
with `cargo-packager`, and uploads the generated packages to the
[GitHub Release](https://github.com/andyngdz/lem/releases) for that tag.

## Current Limitations

- Auto-update is planned follow-up work and is not available yet.
- Start-on-login is planned follow-up work and is not available yet.
- Desktop notification visibility can still depend on OS notification settings,
  focus mode, or do-not-disturb mode.
