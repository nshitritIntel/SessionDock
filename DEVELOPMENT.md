# SessionDock Development

## Safety Model

Stable and Dev are separate applications. Do not test normal changes against the Stable app-data directory, Stable credential service, or production updater feed.

Use this branch flow:

- `master`: authoritative approved production source and current default branch.
- `develop`: integration and Dev-build source.
- `feature/*`, `fix/*`, `chore/*`: focused work merged into `develop` by pull request.
- `main`: reserved future production branch name; do not create or migrate to it without explicit owner approval.

Never merge to `master`, create a production tag, or run a production workflow without explicit owner approval.

## Prerequisites

- Node.js 20
- npm
- Rust 1.89 or newer with Cargo
- Tauri 2 platform prerequisites
- Windows: Visual Studio C++ Build Tools and WebView2
- macOS: Xcode command-line tools; both Rust Apple targets for universal packaging

Install dependencies:

```powershell
npm ci
```

## Local Checks

```powershell
./scripts/validate-version.ps1
./scripts/verify-edition-config.ps1
npx tsc --noEmit
npm run lint
npm test
npm run build
Push-Location src-tauri
cargo fmt -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
Pop-Location
```

## Run Stable Source Locally

Browser preview:

```powershell
npm run dev
```

Native Tauri development:

```powershell
npm run tauri -- dev
```

Native Stable development uses the production identity. Do not run it against real data for experimental schema work.

## Bug Fix And Feature Quick Start

1. Start from current `develop` and create `fix/<topic>` or `feature/<topic>`.
2. Implement and test the smallest focused change without using production data or credentials.
3. Run the local checks above and document every blocked/manual acceptance item.
4. Merge through a pull request into `develop` after CI passes and material findings are addressed. Reserve the required independent human review for the complete candidate going to `master`.
5. Use the automatic Windows Dev build or manually select a platform/version.
6. Install SessionDock Dev and execute the applicable acceptance checklist with disposable data.
7. Repeat on a new Dev version. Do not merge to `master`, tag, prepare, or publish production without separate owner approvals.

## Run SessionDock Dev

```powershell
npm run tauri:dev
```

The Dev command merges `src-tauri/tauri.dev.conf.json`, enables Cargo feature `dev-edition`, loads `.env.dev`, uses the existing application icon with a Dev title/badge, isolates persistent storage, and omits the production updater.

## Build Windows Dev

```powershell
npm run tauri:build:dev -- --bundles nsis
```

The installer is under `src-tauri/target/release/bundle/nsis/`. It installs as **SessionDock Dev** with identifier `com.sessiondock.app.dev` and can coexist with Stable.

Do not sign Dev builds with production updater keys. Normal Dev builds keep updater artifacts and commands disabled. Only the protected private publication workflow enables `dev-updater`, injects the dedicated Dev public key, and creates signed updater artifacts.

## Build macOS Dev

On macOS:

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm ci
npm run tauri:build:dev -- --target universal-apple-darwin --bundles app,dmg
```

Output is under `src-tauri/target/universal-apple-darwin/release/bundle/`. The bundle is named **SessionDock Dev** and uses `com.sessiondock.app.dev`.

Without Apple signing and notarization credentials, the Dev app is not production-distributable and may be blocked by Gatekeeper. Do not disable Gatekeeper or remove quarantine globally. Use a disposable test machine and document any local exception.

## GitHub Dev Builds

Every non-documentation push to `develop` runs [SessionDock Dev Build](https://github.com/nshitritIntel/SessionDock/actions/workflows/dev-build.yml) for Windows. The workflow advances the current Stable patch and derives a unique version such as `2.1.3-dev.47` from the GitHub run number. That version is embedded in application and installer metadata, not only the artifact name.

For an explicit Dev or release-candidate number, run the workflow manually from the desired branch, enter a version such as `2.2.0-dev.1` or `2.2.0-rc.1`, and choose Windows, macOS, or both. macOS packaging is manual opt-in and never delays automatic Windows artifacts.

The workflow:

- has read-only repository permission;
- receives no production signing or Apple secrets;
- does not create or modify a GitHub Release;
- verifies package identity and version metadata;
- uploads platform-specific installers and SHA-256 files for 30 days.

To download the latest installer:

1. Open the persistent workflow link above.
2. Select the newest successful run on `develop`.
3. Under **Artifacts**, download `SessionDock-<version>-Windows-x64` or the explicitly requested macOS artifact.
4. Extract the ZIP and verify the installer against its `.sha256` file before running it.

Artifact URLs expire and must not be documented as permanent links. The workflow page remains the stable navigation entry point.

Actions artifacts in a public repository are not confidential. Never package credentials, production databases, logs, private keys, or customer data.

Normal Actions Dev builds remain manual-install artifacts. The owner-approved [Publish Private Dev Release](https://github.com/nshitritIntel/SessionDock/actions/workflows/publish-dev-release.yml) workflow builds an updater-enabled Windows package with separate Dev signing credentials and publishes it to the private distribution repository. It must run from `develop`, requires the `development-distribution` Environment approval and exact confirmation, and refuses duplicate, cross-channel, or out-of-order versions.

Private updates are not operational until an updater-enabled release has been published and tested from an older Dev installation. In an updater-enabled build, configure a fine-grained read-only token for `SessionDock-Dev-Releases` under **Settings > Security > Private Dev updates**. The token is stored only in the `sessiondock-dev` OS-vault namespace. See `docs/PRIVATE_DEV_DISTRIBUTION.md`.

Verify an installed build in **Settings > About**. The panel shows and copies the edition, full version, source commit, branch, build date/number, update channel, OS, and architecture.

## Safe Dev Data Initialization

1. In Stable, export JSON or CSV from Settings > Data.
2. Review and sanitize hostnames, usernames, notes, and topology metadata.
3. Start SessionDock Dev and import the sanitized file explicitly.
4. Create Dev-only test credentials manually.

Exports omit credentials, vault references, private-key paths, and jump-host relationships. Never copy Stable's database or app-data directory into Dev.

## Expected Isolation

Windows:

- Stable data: `%APPDATA%\com.sessiondock.app`
- Dev data: `%APPDATA%\com.sessiondock.app.dev`
- Stable credentials: service `sessiondock`
- Dev credentials: service `sessiondock-dev`

macOS:

- Stable data: `~/Library/Application Support/com.sessiondock.app`
- Dev data: `~/Library/Application Support/com.sessiondock.app.dev`
- Stable app: `SessionDock.app`
- Dev app: `SessionDock Dev.app`

See `docs/ACCEPTANCE_TESTS.md` for side-by-side verification.
