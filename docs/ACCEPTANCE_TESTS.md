# Stable/Dev Acceptance Tests

Use disposable test accounts and infrastructure. Never use production credentials or run experimental migrations against the Stable database.

Status values are `PASS`, `FAIL`, `BLOCKED`, or `NOT TESTED`.

## Current Infrastructure Validation

| Test                               | Status     | Evidence                                                                                                                                            |
| ---------------------------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Edition configuration              | PASS       | `scripts/verify-edition-config.ps1` validates names, identifiers, updater trust separation, preserved icons, vault namespace, and plugin exclusion. |
| Frontend persistence keys          | PASS       | `src/test/edition.test.ts` verifies Stable keys remain unchanged and Dev keys gain `-dev`.                                                          |
| Credential namespace compile modes | PASS       | Rust edition tests pass in default and `dev-edition` modes.                                                                                         |
| Database pre-migration backup      | PASS       | Rust tests verify a v2 backup preserves data before migration.                                                                                      |
| Newer-schema rejection             | PASS       | Rust test verifies schema 999 is rejected without modifying sentinel data.                                                                          |
| Terminal log namespace             | PASS       | Focused test passes in Stable and Dev feature modes.                                                                                                |
| Workflow safety                    | PASS       | `scripts/verify-workflow-safety.ps1` verifies pinned actions, read-only Dev permissions, manual production triggers, one publication path, and version-bound Dev signing. |
| Private Dev updater unit gates     | PASS       | Rust and React tests cover strict Dev versions, token validation, disabled state, credential clearing, checked-version install, and session warning. |
| Private distribution configuration | PASS      | Dedicated private repository, protected Environment, separate signing credentials, public variables, and scoped publication token are configured. |
| Windows Dev package generation     | PASS       | Clean-target NSIS build produced `SessionDock Dev` version `2.1.3-dev.999`; product metadata and SHA-256 were verified.                             |
| Windows side-by-side installation  | NOT TESTED | Requires installation on a disposable Windows machine.                                                                                              |
| macOS Dev app/DMG                  | BLOCKED    | Requires macOS runner/device; signing/notarization credentials are not verified.                                                                    |
| Rust dependency audit              | BLOCKED    | Local RustSec database fetch failed at the network boundary; the security workflow retains the audit gate.                                          |
| GitHub protection denial           | BLOCKED    | Owner must configure and verify branch/tag/environment settings.                                                                                    |

## Requirement Status Ledger

These statuses describe executed acceptance evidence as of 2026-12-03. Automated configuration or unit evidence is named explicitly; it does not imply a packaged manual workflow was exercised.

### Installation And Isolation

| Scenario                                       | Status     | Evidence or blocker                                                                    |
| ---------------------------------------------- | ---------- | -------------------------------------------------------------------------------------- |
| Stable and Dev install simultaneously          | NOT TESTED | Requires a disposable Windows/macOS machine.                                           |
| Stable and Dev run simultaneously              | NOT TESTED | Requires packaged side-by-side execution.                                              |
| Different application identifiers              | PASS       | Edition verifier executed against both Tauri configurations.                           |
| Different runtime data directories             | NOT TESTED | Identifier derivation reviewed; runtime paths still require side-by-side observation.  |
| Separate SQLite databases                      | NOT TESTED | Rust opens under identifier-derived app data; runtime files still require observation. |
| Separate secure vault services                 | PASS       | Stable and Dev Rust feature tests executed for `sessiondock` and `sessiondock-dev`.    |
| Creating a Dev session leaves Stable unchanged | NOT TESTED | Requires disposable side-by-side data.                                                 |
| Deleting a Dev session leaves Stable unchanged | NOT TESTED | Requires disposable side-by-side data.                                                 |
| Updating Dev leaves Stable unchanged           | NOT TESTED | Requires installation of two Dev versions beside Stable.                               |
| Uninstalling Dev preserves Stable and its data | NOT TESTED | Destructive lifecycle test requires a disposable machine and backups.                  |

### Existing Functionality In A Packaged Dev Build

| Scenario                                 | Status     | Evidence or blocker                                                                   |
| ---------------------------------------- | ---------- | ------------------------------------------------------------------------------------- |
| SSH connections                          | NOT TESTED | Do not use production hosts; requires disposable SSH target.                          |
| VNC connections                          | NOT TESTED | Requires disposable VNC target.                                                       |
| SFTP functionality                       | NOT TESTED | Requires disposable SSH/SFTP target.                                                  |
| Terminal tabs and split sessions         | NOT TESTED | Requires packaged UI smoke test.                                                      |
| MultiExec                                | NOT TESTED | Requires multiple disposable SSH targets.                                             |
| Credentials management                   | NOT TESTED | Requires disposable OS-vault entries.                                                 |
| Network Health monitoring                | NOT TESTED | Requires sanitized test device/fixtures and packaged worker.                          |
| Background monitoring isolation          | NOT TESTED | Requires Stable and Dev running together.                                             |
| Closing Dev preserves Stable connections | NOT TESTED | Requires simultaneous live test sessions.                                             |
| Import/export functionality              | NOT TESTED | Automated regression tests exist; packaged round trip still requires disposable data. |

### Update Safety

| Scenario                                               | Status     | Evidence or blocker                                                                                             |
| ------------------------------------------------------ | ---------- | --------------------------------------------------------------------------------------------------------------- |
| Stable never detects a Dev update                      | PASS       | Dev builds do not publish a GitHub Release or production manifest; production endpoint remained unchanged.      |
| Dev never installs a production update                 | PASS       | Dev clears Stable updater trust and excludes the updater plugin; verifier executed.                             |
| Invalid Dev update signatures are rejected             | BLOCKED    | Native signature verification is configured; requires a published updater-enabled package and tampered fixture. |
| Corrupted Dev packages are rejected                    | BLOCKED    | Signed native install path is configured; requires a published package and corrupted fixture.                  |
| Failed builds never become valid updates               | PASS       | Publication remains draft until tests, package checks, checksum, signature, manifest, and redownload verification pass. |
| Authenticated private update discovery                 | PASS       | Packaged `dev.12` retained the saved token and discovered signed private update `dev.13` through the authenticated API and Windows PAC/WPAD path. |
| Published signature version binding                    | PASS       | With an ephemeral key, the publication verifier accepted the signed bytes and exact version, then rejected tampered bytes and a mismatched version. |
| Signed Dev update installation                         | FAIL       | Installed `dev.14` discovered `dev.15`, but Tauri rejected its legacy signature because it did not bind the announced version. A newly published version-bound target is required. |
| Dev updates preserve Dev data                          | NOT TESTED | Requires installation of two packaged Dev versions.                                                             |
| Update failure leaves Dev usable                       | NOT TESTED | Backend restarts monitoring after install failure; packaged failure injection is required.                      |
| Active operations are not interrupted without approval | PASS       | React test verifies active-session closure is disclosed before the checked version is submitted for install.    |
| Dev workflows cannot publish production                | PASS       | Static workflow validation confirms read-only Dev permissions and no release operations/secrets.                |
| Production publication requires authorization          | BLOCKED    | Workflow gates exist; GitHub Environment/reviewer denial behavior must be configured and executed by the owner. |

### Versioning And Recovery

| Scenario                                      | Status     | Evidence or blocker                                                                                 |
| --------------------------------------------- | ---------- | --------------------------------------------------------------------------------------------------- |
| Installer metadata matches full Dev version   | PASS       | Clean NSIS installer reported `2.1.3-dev.999`.                                                      |
| About dialog matches installed Dev version    | NOT TESTED | Backend/UI tests pass; packaged About screen still requires manual observation.                     |
| Commit SHA matches source revision            | NOT TESTED | CI injection is configured; packaged About screen still requires comparison.                        |
| Dev version ordering is monotonic             | PASS       | Workflow derives next-patch `dev.<run_number>` and cancels superseded same-ref builds.              |
| Database migration creates a valid backup     | PASS       | Rust migration tests executed against disposable SQLite data.                                       |
| Database recovery succeeds                    | NOT TESTED | Follow `ROLLBACK.md` using disposable data.                                                         |
| Windows packaging configuration remains valid | PASS       | Clean-target NSIS package and metadata verification completed.                                      |
| macOS packaging configuration remains valid   | BLOCKED    | Requires a macOS 15 runner and physical Apple Silicon acceptance; signing/notarization unavailable. |

## 1. Side-By-Side Installation

1. Back up existing Stable data.
2. Install the current approved Stable installer.
3. Install a SessionDock Dev Actions artifact.
4. Verify separate application entries, install paths, shortcuts, and names; verify both editions retain the existing application icon.

Expected: both remain installed independently. Record installer versions and paths.

## 2. Simultaneous Operation

1. Launch Stable and Dev together.
2. Open separate non-production test sessions.
3. Confirm both processes and monitor workers remain active.

Expected: neither closes, upgrades, signals, or controls the other.

## 3. Data Separation

1. Record Stable session/folder counts.
2. Create, edit, and delete a Dev-only saved session and folder.
3. Restart both editions.

Expected: only Dev changes. Compare edition-specific databases and UI state.

## 4. Credential Separation

1. Save a unique test credential in Dev.
2. Search Stable credential profiles and the Stable OS-vault service.
3. Delete the Dev credential.

Expected: Stable never discovers, changes, or deletes it.

## 5. Database Isolation

1. Copy disposable Dev data.
2. Apply a test-only forward migration in a disposable branch/build.
3. Compare Stable database hash/schema before and after.

Expected: Stable is unchanged; Dev creates a pre-migration backup.

## 6. Development Update

Normal Dev builds intentionally keep automatic updates disabled. Build `X.Y.Z-dev.N+1` and install it manually over Dev.

Expected: Dev upgrades without touching Stable. No production updater request occurs.

For private updater acceptance, publish two monotonic updater-enabled versions through `publish-dev-release.yml`. Configure a read-only fine-grained token in **Settings > Security**, install the older version, check for the newer version, approve session closure/restart, and verify Dev data and Stable remain unchanged.

## 7. Stable Update Protection

1. Produce a Dev Actions artifact without creating a GitHub Release.
2. Trigger Stable's update check against the unchanged production feed.

Expected: Stable does not see or install the Dev build.

## 8. Approval Protection

After owner settings are configured:

1. Attempt draft preparation as a non-owner or with incorrect confirmation.
2. Attempt publication without approving `production-release`.
3. Attempt a direct push/force-push to `master` and a protected `v*` tag mutation using a non-owner test identity.

Expected: each action is denied. Do not publish a real release for this test.

## 9. Windows Packaging

Verify Add/Remove Programs identity, install directories, Start Menu/desktop shortcuts, executable launch, preserved icon, Dev title/badge, uninstall behavior, and no Stable updater access.

Expected: independent lifecycle and data.

## 10. macOS Packaging

On physical Apple Silicon, verify both app bundles, bundle identifiers, Application Support roots, simultaneous launch, Gatekeeper behavior, signing, notarization, and no Stable updater access.

Expected: independent lifecycle and data. Unsigned Dev behavior must be reported, not bypassed silently.

## 11. Existing User Compatibility

1. Clone a sanitized v2.1.2 Stable app-data fixture and matching test vault entries.
2. Launch a candidate Stable build.
3. Verify sessions, folders, settings, credentials, host keys, monitor definitions/history/incidents, and reconnect behavior.

Expected: existing data remains usable and a pre-migration backup exists if schema changed.

## 12. Rollback

Follow `ROLLBACK.md` using disposable data for both a schema-compatible binary rollback and a database-backup restore.

Expected: recovery succeeds only within documented compatibility limits; unsupported downgrade remains blocked.

## Test Record

For every run, record date, operator, OS/architecture, Stable and Dev versions, commit, schema versions, artifact hashes, status, and evidence. Never convert `BLOCKED` or `NOT TESTED` to `PASS` without execution.
