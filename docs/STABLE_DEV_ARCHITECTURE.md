# Stable And Dev Architecture

## Audit Baseline

The audited production baseline is SessionDock v2.1.2 on `master`. The remote `develop` branch exists for integration, `master` remains the default and authoritative production branch, and remote `main` does not exist. Creating or migrating to `main`, changing the default branch, configuring protections, and merging this infrastructure into production are owner-controlled actions.

SessionDock uses React, TypeScript, Vite, Zustand, Tauri 2, Rust, rusqlite/SQLite, and the platform-native credential vault. Windows ships as a per-machine NSIS installer. The macOS workflow builds a universal Apple Silicon/Intel app and DMG but requires valid Apple signing and notarization credentials.

## Identity Matrix

| Boundary                 | Stable                             | Dev                                           |
| ------------------------ | ---------------------------------- | --------------------------------------------- |
| Product name             | SessionDock                        | SessionDock Dev                               |
| Tauri identifier         | `com.sessiondock.app`              | `com.sessiondock.app.dev`                     |
| Cargo feature            | default                            | `dev-edition`                                 |
| Windows install identity | SessionDock                        | SessionDock Dev                               |
| macOS bundle identifier  | `com.sessiondock.app`              | `com.sessiondock.app.dev`                     |
| App data root            | Identifier-derived Stable root     | Identifier-derived Dev root                   |
| SQLite                   | `sessiondock.db` under Stable root | `sessiondock.db` under Dev root               |
| WebView storage/cache    | Stable identifier/root             | Dev identifier/root plus `-dev` Zustand keys  |
| Credential service       | `sessiondock`                      | `sessiondock-dev`                             |
| Monitor worker files     | Stable app-data root               | Dev app-data root                             |
| Terminal log prefix      | `sessiondock-*`                    | `sessiondock-dev-*`                           |
| Updater                  | Signed production GitHub feed      | Plugin excluded; private channel blocked      |
| Branding                 | Existing icon/UI                   | Existing icon, Dev window title/sidebar badge |

Changing Stable identity would orphan existing settings, sessions, and credentials, so Stable constants must remain unchanged.

## Persistence Boundaries

Tauri derives application data, WebView storage, and cache from the application identifier. Rust opens `sessiondock.db` and starts the detached monitor worker only inside that edition-specific app-data root. Dev therefore cannot migrate or schedule work against the Stable database.

Zustand stores also use explicit Dev suffixes. This protects local browser previews where Stable and Dev may otherwise share the same localhost origin.

Credentials remain in Windows Credential Manager or macOS Keychain. Dev uses a different service name and does not migrate or discover Stable secrets. Private-key files remain user-managed external files; Dev imports never copy them.

Terminal logging is opt-in and writes only to a directory explicitly selected by the user. Edition-specific filename prefixes and create-new file semantics prevent accidental replacement even when a user deliberately selects one shared directory.

## Development Data Import

Use Stable's explicit JSON or CSV export and import the file from Dev. Normal exports omit credentials, vault references, private-key paths, and jump-host relationships. Treat hostnames, usernames, notes, and topology metadata as sensitive even though no passwords are included. Prefer sanitized test data.

Never copy Stable's SQLite database, WebView directory, credential entries, or app-data directory into Dev.

## Database Compatibility

The current schema ceiling is 14. A binary refuses to open a database with a newer schema. Before a forward migration, SQLite's online backup API creates a non-overwriting file named:

`sessiondock.db.pre-migration-v<from>-to-v<to>.bak`

A failed backup blocks migration. Backups contain infrastructure metadata and must receive the same filesystem protection as the database. Restoring a backup is a manual recovery action documented in `ROLLBACK.md`.

## Update And Distribution Boundaries

Stable registers Tauri's signed updater and uses the existing production endpoint. Dev excludes the updater plugin at compile time, explicitly clears the inherited Stable public key, suppresses update UI, and disables updater artifact generation. Pushes to `develop` automatically create versioned Windows GitHub Actions artifacts; macOS is available only through manual opt-in. Artifacts include SHA-256 files, are retained for 30 days, and never become GitHub Releases.

Artifacts from a public repository are not confidential. Do not include secrets or real user data. Private authenticated distribution and Dev auto-update remain blocked pending the owner-approved setup in `docs/PRIVATE_DEV_DISTRIBUTION.md`.

## Production Release Flow

Production preparation and publication are separate manual workflows:

1. `release.yml` verifies the owner, stable tag, version, and `master` ancestry; runs tests and audits; and creates a signed draft behind `production-build` approval.
2. The owner installs and validates the candidate.
3. `publish-release.yml` independently verifies owner confirmation, `master` ancestry, draft state, artifact names, manifest version, installer URL, and detached signature before `production-release` approval publishes it.

No branch push, tag push, pull-request merge, CI success, or Dev build publishes a production release.

## Known Limitations

- GitHub protections and environments are repository settings and are not active until the owner configures and verifies them.
- macOS Dev artifacts are unsigned unless separate non-production signing credentials are supplied; Gatekeeper behavior requires testing on physical Apple Silicon hardware.
- Stable v2.1.2 predates the schema-ceiling guard. The protection becomes effective only in a future explicitly approved Stable release.
- Database downgrade is not automatic. Binary rollback and database rollback are separate decisions.
