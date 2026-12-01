# Stable/Dev Acceptance Tests

Use disposable test accounts and infrastructure. Never use production credentials or run experimental migrations against the Stable database.

Status values are `PASS`, `FAIL`, `BLOCKED`, or `NOT TESTED`.

## Current Infrastructure Validation

| Test                               | Status     | Evidence                                                                                                                            |
| ---------------------------------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Edition configuration              | PASS       | `scripts/verify-edition-config.ps1` validates names, identifiers, updater separation, icons, vault namespace, and plugin exclusion. |
| Frontend persistence keys          | PASS       | `src/test/edition.test.ts` verifies Stable keys remain unchanged and Dev keys gain `-dev`.                                          |
| Credential namespace compile modes | PASS       | Rust edition tests pass in default and `dev-edition` modes.                                                                         |
| Database pre-migration backup      | PASS       | Rust tests verify a v2 backup preserves data before migration.                                                                      |
| Newer-schema rejection             | PASS       | Rust test verifies schema 999 is rejected without modifying sentinel data.                                                          |
| Terminal log namespace             | PASS       | Focused test passes in Stable and Dev feature modes.                                                                                |
| Workflow safety                    | PASS       | YAML parsing and static checks verify pinned actions, manual production triggers, and one publication path.                         |
| Windows Dev package generation     | PASS       | Local NSIS build produced a `SessionDock Dev` installer with no updater signature or manifest.                                      |
| Windows side-by-side installation  | NOT TESTED | Requires installation on a disposable Windows machine.                                                                              |
| macOS Dev app/DMG                  | BLOCKED    | Requires macOS runner/device; signing/notarization credentials are not verified.                                                    |
| Rust dependency audit              | BLOCKED    | Local RustSec database fetch failed at the network boundary; the production workflow retains the audit gate.                        |
| GitHub protection denial           | BLOCKED    | Owner must configure and verify branch/tag/environment settings.                                                                    |

## 1. Side-By-Side Installation

1. Back up existing Stable data.
2. Install the current approved Stable installer.
3. Install a SessionDock Dev Actions artifact.
4. Verify separate application entries, install paths, shortcuts, names, and icons.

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

Dev automatic updates are intentionally disabled. Build `X.Y.Z-dev.N+1` and install it manually over Dev.

Expected: Dev upgrades without touching Stable. No production updater request occurs.

## 7. Stable Update Protection

1. Produce a Dev Actions artifact without creating a GitHub Release.
2. Trigger Stable's update check against the unchanged production feed.

Expected: Stable does not see or install the Dev build.

## 8. Approval Protection

After owner settings are configured:

1. Attempt draft preparation as a non-owner or with incorrect confirmation.
2. Attempt publication without approving `production-release`.
3. Attempt a direct push/force-push to `main` and a protected `v*` tag mutation using a non-owner test identity.

Expected: each action is denied. Do not publish a real release for this test.

## 9. Windows Packaging

Verify Add/Remove Programs identity, install directories, Start Menu/desktop shortcuts, executable launch, DEV icon/title/badge, uninstall behavior, and no Stable updater access.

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
