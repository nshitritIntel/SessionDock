# Development Infrastructure Audit

Audit date: 2026-12-03

## Verified Repository State

- GitHub default and authoritative production branch: `master` at `0c6af808ea33f7aa704b39005f3d8cb27209bb54`.
- Integration branch: `develop`; no remote `main` branch exists.
- Latest production tag at audit: `v2.1.2`; no newer production tag was found.
- Production preparation, publication, and macOS artifact workflows are manual and separate.
- A `develop` push cannot trigger any production release workflow.
- GitHub Environments, branch rules, tag rules, and required reviewers cannot be verified or configured from repository files.

## Confirmed Isolation

| Boundary               | Stable                   | Development                    | Evidence status                    |
| ---------------------- | ------------------------ | ------------------------------ | ---------------------------------- |
| Product identity       | `SessionDock`            | `SessionDock Dev`              | Automated configuration check      |
| Application identifier | `com.sessiondock.app`    | `com.sessiondock.app.dev`      | Automated configuration check      |
| App-data/database root | Stable identifier root   | Dev identifier root            | Configuration and Rust path review |
| Credential service     | `sessiondock`            | `sessiondock-dev`              | Rust tests in both feature modes   |
| Frontend persistence   | Existing keys            | `-dev` keys                    | Frontend unit tests                |
| Terminal logs          | `sessiondock-*`          | `sessiondock-dev-*`            | Rust tests                         |
| Monitor worker         | Stable app-data argument | Dev app-data argument          | Rust ownership review              |
| Updater                | Production signed feed   | Feature-gated private signed feed | Compile/configuration review     |
| Icons                  | Existing icons           | Existing icons                 | Configuration check                |
| Window identification  | SessionDock              | SessionDock Dev and DEV badge  | UI/configuration review            |

Simultaneous installation, execution, repair, update, and uninstall remain manual acceptance tests; code/configuration review is not a substitute for executing them.

## Confirmed Safety Controls

- Stable updater endpoint and public key remain unchanged.
- Dev explicitly clears the inherited updater public key and does not compile the updater plugin.
- Database schema ceiling is 14; newer schemas fail closed.
- A validated non-overwriting SQLite online backup is created before forward migration.
- Dev workflows have read-only repository permission and no production signing secrets.
- Production draft preparation and final publication require separate manual invocations, exact confirmations, owner identity, protected environments, and production ancestry.
- Release workflows refuse to replace existing releases or same-name assets.
- External workflow actions are pinned to exact commit SHAs.
- Private Dev publication is manual, owner-confirmed, Environment-approved, restricted to `develop`, and writes only to the dedicated private distribution repository.
- Dev update requests use a backend-only read token from the isolated OS vault and a dedicated public key; strict comparison rejects Stable, RC, replay, downgrade, and cross-channel versions.
- Private Dev publication requires the updater signature's authenticated trusted comment to bind the exact manifest version.

## Corrected Issues

- Production workflows referenced nonexistent `main`; ancestry checks now use authoritative `master`. The optional `master` to `main` migration remains owner-controlled.
- Dev used alternate icon assets despite the no-branding-change requirement; Dev now reuses the existing application icons.
- Dev could inherit the production updater public key through merged Tauri configuration; Dev now explicitly clears it.
- Dev artifact labels did not match internal package metadata; generated build configuration now applies the full prerelease version.
- About information was incomplete and platform-hardcoded; it now reports edition, full version, source revision, branch, date, build number, update channel, OS, and architecture.
- Dev artifacts lacked checksums and expired after 14 days; platform packages now include SHA-256 files and use 30-day retention.
- GitHub-owned actions used Node 20 action runtimes; checkout/setup-node are upgraded to verified v6 commit SHAs.

## Remaining Risks And Blockers

- Public Actions artifacts remain non-confidential manual fallbacks; only updater-enabled builds may use the private channel.
- Private repository, Environment controls, separate Dev signing credentials, and publication credential are configured. Private discovery succeeds, but a version-bound signed private release has not yet been installed end to end.
- Apple signing/notarization credentials and physical Apple Silicon acceptance testing are unavailable.
- The Dev distribution Environment is configured; production branch/tag/Environment denial behavior still requires separate testing.
- Stable v2.1.2 predates the new schema-ceiling protection; it becomes production-effective only in a future explicitly approved Stable release.
- Windows side-by-side lifecycle and all destructive recovery scenarios require disposable-machine manual testing.

See `docs/PRIVATE_DEV_DISTRIBUTION.md`, `RELEASE_PROCESS.md`, `ROLLBACK.md`, and `docs/ACCEPTANCE_TESTS.md` for required next actions and evidence.
