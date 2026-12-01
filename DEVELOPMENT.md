# SessionDock Development

## Safety Model

Stable and Dev are separate applications. Do not test normal changes against the Stable app-data directory, Stable credential service, or production updater feed.

Use this branch flow:

- `main`: approved production source only.
- `develop`: integration and Dev-build source.
- `feature/*`, `fix/*`, `chore/*`: focused work merged into `develop` by pull request.
- `master`: transitional production branch; retain and protect it until the owner completes the documented cutover.

Never merge to `main`, create a production tag, or run a production workflow without explicit owner approval.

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

## Run SessionDock Dev

```powershell
npm run tauri:dev
```

The Dev command merges `src-tauri/tauri.dev.conf.json`, enables Cargo feature `dev-edition`, loads `.env.dev`, uses the Dev icon/title, isolates persistent storage, and omits the production updater.

## Build Windows Dev

```powershell
npm run tauri:build:dev -- --bundles nsis
```

The installer is under `src-tauri/target/release/bundle/nsis/`. It installs as **SessionDock Dev** with identifier `com.sessiondock.app.dev` and can coexist with Stable.

Do not sign Dev builds with production updater keys. Dev updater artifacts are disabled.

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

Every push to `develop` runs **SessionDock Dev Build** for Windows. The workflow derives an artifact version such as `2.1.2-dev.47` from the package version and GitHub run number.

For an explicit Dev or release-candidate number, run the workflow manually from the desired branch, enter a version such as `2.2.0-dev.1` or `2.2.0-rc.1`, and choose Windows, macOS, or both. macOS packaging is manual opt-in and never delays automatic Windows artifacts.

The workflow:

- has read-only repository permission;
- receives no production signing or Apple secrets;
- does not create or modify a GitHub Release;
- uploads unambiguous Actions artifacts for 14 days.

Actions artifacts in a public repository are not confidential. Never package credentials, production databases, logs, private keys, or customer data.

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
