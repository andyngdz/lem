# Add Release Workflow And README

## Problem

Lem can be built locally, but the repository has no release workflow, no root
README, and no packaged downloads for users. Users need installable artifacts
for Windows, macOS, and Linux, plus clear documentation that Lem is an
unofficial wrapper around Facebook Messages.

## Goals

- Publish multi-platform desktop packages from pushed version tags such as
  `v0.1.0`.
- Use a packaging path that can support a later in-app auto-update change.
- Document local development, release usage, unsigned-package warnings, and the
  unofficial Facebook/Meta relationship.
- Keep this change limited to release packaging and documentation.

## Non-Goals

- Implement in-app auto-update.
- Add start-on-login support.
- Add code signing, notarization, or paid certificate management.
- Publish to Microsoft Store, Apple notarized channels, Homebrew, apt repos, or
  other package registries.
- Change Lem runtime behavior.

## Research Brief

**Local Context Read:**

- `Cargo.toml`: Rust desktop app named `lem`, version `0.1.0`.
- `package.json`: TypeScript bridge build and check scripts.
- `src/features/notification_bridge/README.md`: compiled bridge artifact is
  checked in because Rust includes it at compile time.
- `openspec/specs/lem-desktop-wrapper/spec.md`: existing desktop wrapper scope.

**Current Docs Checked:**

- `cargo-packager` docs: supports macOS DMG/app, Linux deb/AppImage, Windows
  NSIS/MSI, and package signing outputs.
- `cargo-packager-updater` docs: future updater expects signed release metadata
  and package formats such as app, AppImage, NSIS, and WiX/MSI.
- `cargo-dist` docs: strong tag-driven GitHub Release automation, but macOS
  DMG/app support is listed as future work.
- GitHub Actions docs: tag `push` filters can trigger workflows only for
  release tags.

**Decision:**

Use `cargo-packager` instead of `cargo-dist` or custom scripts. It fits a GUI
desktop wrapper better because it can generate native app bundles/installers for
Windows, macOS, and Linux, and it keeps the future auto-update path aligned with
`cargo-packager-updater`.

## Design

Add a `Packager.toml` at the repository root. Configure Lem metadata, the
bundled icon, the release build command, and platform package formats:

- Windows: NSIS `.exe` installer.
- macOS: `.app` bundle and `.dmg`.
- Linux: AppImage and `.deb`.

Add a GitHub Actions release workflow at `.github/workflows/release.yml`.
The workflow triggers on pushed `v*` tags, runs package jobs on
`windows-latest`, `macos-latest`, and `ubuntu-latest`, installs Rust, Node, and
`cargo-packager`, verifies the pushed tag matches `Cargo.toml`'s package
version, builds the TypeScript notification bridge, packages the app, and uploads
the generated packages to a GitHub Release for that tag.

The release workflow will publish unsigned packages. It will document clear
extension points for future signing secrets, but it will not require signing
credentials in this change. The README will tell users that Windows SmartScreen
and macOS Gatekeeper may warn because packages are unsigned.

Add a root `README.md` that explains:

- Lem is a small desktop wrapper for Facebook Messages.
- Lem is not official Facebook or Meta software and is not affiliated with,
  endorsed by, or supported by Facebook/Meta.
- Basic build/check commands for contributors.
- How release tags publish packages.
- Release tags must match the version in `Cargo.toml`.
- How users should pick platform artifacts.
- Unsigned-package warning and future signing expectations.
- Auto-update and start-on-login are planned follow-up work, not current
  behavior.

## Risks / Trade-Offs

- Unsigned Windows and macOS packages can trigger OS trust warnings. This is
  accepted for the first release workflow and documented clearly.
- macOS packages built in CI may still need later signing/notarization before
  they feel smooth for non-technical users.
- Linux AppImage/deb packaging can require system packages on the CI runner; the
  workflow should install only the required packaging prerequisites.
- Future auto-update will need release signatures, public key configuration, and
  app-side update UX. This design prepares package format alignment but does not
  implement the updater.

## Testing

- Review the release workflow YAML and let GitHub Actions perform full runner
  validation after the workflow lands on the default branch.
- Run `npm run check:bridge`.
- Run `cargo check --workspace --all-targets --all-features`.
- Run `openspec validate add-release-workflow-docs --type change --strict`.
- After implementation, tag-triggered publishing must be manually verified on a
  test tag before calling the release process production-ready.
