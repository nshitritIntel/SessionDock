# SessionDock Agent Rules

These instructions apply to every human or AI-assisted change in this repository.

## Production Safety

- Treat existing SessionDock users, credentials, sessions, monitoring data, and update access as production-critical.
- Perform normal work on `develop`, `feature/*`, `fix/*`, or `chore/*`, never directly on `main`.
- During the branch migration, treat both `master` and `main` as production branches.
- Never merge into a production branch without explicit approval from the repository owner.
- Never publish, edit, replace, retag, or delete a production release without separate explicit owner approval.
- Approval to merge is not approval to publish. Passing tests, an approved pull request, or a prepared draft is not publication approval.
- Never trigger a production workflow, change the production updater feed, or deploy a development artifact to Stable users during ordinary development.
- Never bypass branch, tag, environment, review, or workflow approval protections.
- Never force-push or rewrite production branch or release-tag history.

## Stable And Dev Isolation

- Preserve Stable identity: `SessionDock`, `com.sessiondock.app`, vault service `sessiondock`, and the existing signed updater endpoint.
- Preserve Dev identity: `SessionDock Dev`, `com.sessiondock.app.dev`, Cargo feature `dev-edition`, and vault service `sessiondock-dev`.
- Dev builds must not register the production updater or use production signing/notarization secrets.
- Keep Stable and Dev databases, WebView storage, settings, cache, logs, monitor workers, and credentials isolated.
- Do not copy Stable credentials, private keys, databases, or WebView storage into Dev automatically.
- Use explicit credential-free export/import when sample production metadata is needed in Dev.

## Data And Security

- Preserve backward compatibility and user data unless a breaking change has explicit owner approval and a recovery plan.
- Never run experimental migrations against a Stable database.
- Add a tested pre-migration backup for every forward schema change and update the supported schema ceiling.
- Never promise database downgrade safety unless it has been demonstrated against disposable data.
- Keep secrets in Windows Credential Manager or macOS Keychain. Never place secrets in SQLite, source control, logs, exports, artifacts, frontend persistence, or workflow output.
- Preserve SSH host-key verification, updater signatures, TLS validation, encryption, and least-privilege IPC.
- Do not expose production release credentials to pull-request or Dev-build workflows.

## Engineering And Release Discipline

- Respect existing architecture and project skills under `.github/skills/`.
- Keep changes focused; do not redesign unrelated product behavior during infrastructure work.
- Run relevant frontend, Rust, security, packaging, and isolation checks before proposing a release.
- Record every acceptance test as `PASS`, `FAIL`, `BLOCKED`, or `NOT TESTED`; never infer a pass.
- Document significant architecture, persistence, migration, security, and release-process changes.
- Explain compatibility, data, updater, credential, and rollback risks before asking for approval.
- Preserve the committed `release/` archive. Add new published Windows installers and signatures through a reviewed pull request; never replace existing files.

See `DEVELOPMENT.md`, `RELEASE_PROCESS.md`, `ROLLBACK.md`, and `docs/STABLE_DEV_ARCHITECTURE.md` before changing build, persistence, updater, or release behavior.
