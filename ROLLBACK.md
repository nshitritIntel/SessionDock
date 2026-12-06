# Rollback And Recovery

## Principles

- Preserve every published release, tag, installer, signature, and committed archive artifact.
- Binary rollback and database rollback are separate operations.
- Never overwrite a release artifact or repoint an existing tag.
- Never open a newer database with an older binary unless schema compatibility has been proven.
- Stop SessionDock and its detached monitor worker before copying or restoring database files.
- Practice recovery with disposable data before relying on it for production.

## Preferred Application Recovery

For a defective release that has not changed the database schema, publish a forward patch after normal approval. A newer fixed version is safer than forcing updater downgrade behavior.

If immediate manual binary rollback is necessary:

1. Disable automatic launch of the defective binary if applicable.
2. Confirm the database schema is supported by the target older version.
3. Back up the current app-data directory before changing binaries.
4. Obtain the historical installer from the immutable GitHub Release or committed `release/` archive.
5. Verify the installer hash and detached signature against recorded release evidence.
6. Uninstall/reinstall only as documented by the platform installer; do not delete app data.
7. Launch against disposable copied data first.

The Tauri updater is upgrade-oriented and must not be presented as an automatic downgrade system.

## Pre-Migration Backups

Before a forward migration, SessionDock creates a consistent SQLite online backup beside the database:

`sessiondock.db.pre-migration-v<from>-to-v<to>.bak`

The file is never overwritten. If backup creation or validation fails, migration stops. The backup contains infrastructure metadata and must be protected like the live database.

## Manual Database Recovery

Use these steps only after confirming the backup's schema is compatible with the binary being restored.

1. Disconnect active sessions and exit every Stable or Dev window for the affected edition.
2. Confirm the detached monitor worker has stopped. Do not kill it while it is writing unless normal shutdown is impossible.
3. Copy the entire affected app-data directory to a timestamped recovery location.
4. Preserve `sessiondock.db`, `sessiondock.db-wal`, and `sessiondock.db-shm` together if they exist.
5. Inspect the backup using SQLite integrity checks against a copy.
6. Rename the current database files; do not delete them.
7. Copy the selected `.bak` to `sessiondock.db` in the same edition-specific directory.
8. Remove stale WAL/SHM files only after preserving them and only while every process is stopped.
9. Launch the compatible edition and verify folders, sessions, monitoring definitions, and incidents before connecting to infrastructure.

Credential-vault entries are not in SQLite backups. Restoring a database may restore metadata references whose vault entries no longer exist; re-enter missing Dev or Stable credentials in the matching edition only.

## Schema Incompatibility

SessionDock rejects a database whose schema version is newer than the binary supports. Do not bypass this guard. Options are:

- reinstall the newer compatible binary;
- restore a verified pre-migration database backup;
- ship a reviewed forward fix;
- perform a purpose-built, tested downgrade migration after explicit owner approval.

No generic automatic downgrade is provided because SQLite DDL and monitoring-history changes may be irreversible.

## Stable/Dev Recovery Boundaries

- Stable recovery uses only `com.sessiondock.app` data and vault service `sessiondock`.
- Dev recovery uses only `com.sessiondock.app.dev` data and vault service `sessiondock-dev`.
- Never restore a Stable database into Dev or a Dev database into Stable as a shortcut.
- Never copy credential-manager records between services automatically.

## Release Feed Recovery

Changing which GitHub Release is `latest`, editing `latest.json`, unpublishing a release, or publishing a replacement affects production users and requires explicit owner approval through the production process.

Do not overwrite a defective artifact. Prefer a new patch release with a higher version. If the owner approves unpublishing an unsafe release, preserve all forensic copies and document exactly how updater eligibility changes.

## Recovery Evidence

Record the affected app version, schema version, app-data path, backup hashes, selected installer hash, timestamps, commands, operator approval, and verification results. Mark unexecuted steps `NOT TESTED`; do not infer success.
