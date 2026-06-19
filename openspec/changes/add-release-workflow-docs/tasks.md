## 1. Packaging Configuration

- [ ] Add `Packager.toml` with Lem metadata, bundled icon settings, release build command, and platform package formats for Windows NSIS, macOS app/DMG, and Linux AppImage/deb.
- [ ] Confirm the package config builds from the checked-in TypeScript bridge artifact and does not require signing credentials.

## 2. Release Workflow

- [ ] Add `.github/workflows/release.yml` triggered by pushed `v*` tags.
- [ ] Add a version guard that fails the workflow when the pushed tag does not match the `Cargo.toml` package version.
- [ ] Configure Windows, macOS, and Linux jobs to install Rust, Node, and `cargo-packager`, run the bridge build/check step, package Lem, and upload generated artifacts to the GitHub Release for the tag.
- [ ] Document future signing extension points without requiring signing secrets in the initial workflow.

## 3. README

- [ ] Add a root `README.md` describing Lem as a small desktop wrapper for Facebook Messages.
- [ ] State clearly that Lem is not official Facebook or Meta software and is not affiliated with, endorsed by, or supported by Facebook/Meta.
- [ ] Document contributor build/check commands, release tag usage, platform artifact selection, unsigned-package warnings, and the planned follow-up scope for auto-update and start-on-login.

## 4. Verification

- [ ] Review the release workflow YAML for syntax and runner assumptions.
- [ ] Run `npm run check:bridge`.
- [ ] Run `cargo check --workspace --all-targets --all-features`.
- [ ] Run `openspec validate add-release-workflow-docs --strict`.
- [ ] After implementation lands, manually verify publishing with a test tag before treating the release process as production-ready.
