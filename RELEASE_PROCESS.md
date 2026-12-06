# Production Release Process

## Authority Boundary

Only the repository owner can authorize a production merge, production preparation, or production publication. These are three distinct decisions.

- Pull-request approval is not merge authorization.
- Merge authorization is not release preparation authorization.
- Draft preparation is not publication authorization.
- Passing tests never grants publication authorization.

## Branch Strategy

- `master`: current authoritative protected production source and default branch.
- `develop`: protected integration source and normal Dev-build branch.
- `feature/*`, `fix/*`, `chore/*`: short-lived pull-request branches.
- `main`: reserved future production branch name; it does not currently exist.

### Owner-Controlled Migration From master

Do not perform these steps through an AI agent without explicit owner approval:

1. Create `main` from the current protected `master` commit.
2. Configure and verify `main` protection before changing the default branch.
3. Set `main` as the GitHub default branch.
4. Create `develop` from protected `main`.
5. Keep `master` read-only and protected for clone compatibility; do not delete or rewrite it.
6. Merge this infrastructure through reviewed pull requests, first to `develop`, then to `main` with separate owner approval.

## Required GitHub Settings

Repository code cannot activate or verify these settings. The owner must configure them in GitHub and test denial behavior.

### Branch Rules For master

- Require a pull request and one independent human review of the complete production candidate at its final commit. Owner merge authorization is separate.
- Require review from Code Owners when configured.
- Dismiss stale approvals after new commits.
- Require successful Windows and macOS CI checks.
- Require conversation resolution.
- Block force pushes and branch deletion.
- Restrict direct pushes to the owner-controlled merge path.
- Do not permit administrators or automation to bypass unintentionally.

Integration PRs into `develop` may merge after CI passes and material findings are addressed; no separate human approval is required for each fix. Enforced GitHub protections still apply. Request human review on the production PR after fixes are integrated, not on every intermediate PR. If the reviewed production commit changes, review the new candidate before merging. `develop` has no production release authority. If the owner later approves migration to `main`, configure equivalent or stronger production rules first.

### Tag Rules

Protect `v*` tags. Restrict stable tag creation and deletion to the repository owner. Never move or recreate a published tag.

### Environments

Create two GitHub Environments with the owner as required reviewer:

1. `production-build`: contains `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, and Apple credentials if used. Restrict deployment branches/tags to protected production refs.
2. `production-release`: has no signing key requirement but requires a fresh owner approval for publication.

Move production signing and notarization secrets from repository scope into `production-build`. Dev and pull-request workflows must not receive them.

## Versioning

- Stable: `MAJOR.MINOR.PATCH`, tag `vMAJOR.MINOR.PATCH`
- Dev: `MAJOR.MINOR.PATCH-dev.N`
- Release candidate: `MAJOR.MINOR.PATCH-rc.N`

Run `scripts/bump-version.ps1` on a development branch and verify `scripts/validate-version.ps1`. Never reuse a version or production tag.

## Development Candidate Loop

1. Merge CI-validated work into `develop` through integration pull requests.
2. Wait for the automatic **SessionDock Dev Build**, or run it manually when an explicit Dev or RC version is required.
3. Download and install the Actions artifact manually.
4. Execute `docs/ACCEPTANCE_TESTS.md` using disposable data.
5. Fix defects on feature/fix branches and repeat with a new Dev number.
6. Record test results. Do not create a production tag or release.

## Merge To Production

After the owner explicitly approves the release candidate:

1. Open a pull request from `develop` to `master`.
2. Review code, data compatibility, schema backup, security, changelog, and rollback plan.
3. Run all required checks.
4. Obtain explicit owner authorization to merge.
5. Merge without publishing anything.

## Prepare A Production Draft

After the production merge receives separate preparation approval:

1. Confirm version fields and changelog on `master`.
2. Create a protected stable tag on the approved `master` commit.
3. Manually run **Prepare Production Release Draft**.
4. Enter the tag and exact confirmation `PREPARE <tag>`.
5. Approve the `production-build` environment deployment.

The workflow verifies owner identity, stable SemVer, `master` ancestry, absence of an existing release, tests, dependency audits, updater secrets, and signatures. It creates a draft only. Drafts do not become the `/releases/latest/` production update feed.

If preparation fails after creating a partial draft, stop. Inspect it manually; do not rerun with replacement semantics or publish partial artifacts.

## Optional macOS Artifacts

Run **macOS Release Artifacts** manually with `ADD MACOS <tag>`. The workflow requires owner identity, `production-build` approval, `master` ancestry, valid Apple credentials, and absence of existing macOS assets.

Windows publication does not have to wait for macOS. Adding macOS artifacts to an already published release is still a production modification and requires this explicit approval path.

## Final Publication

After installing and testing the prepared candidate, the owner must issue separate final approval:

1. Manually run **Publish Production Release**.
2. Enter the tag and exact confirmation `PUBLISH <tag>`.
3. Review the workflow's artifact and signature verification.
4. Approve the `production-release` environment deployment.

Only this workflow changes the draft to a published latest release. That publication makes the signed manifest eligible for Stable update checks.

## Preserve The Installer Archive

After publication, use a non-production branch:

```powershell
./scripts/sync-release-archive.ps1 -Tag v2.2.0
```

The script downloads only the exact published installer and `.sig`, refuses drafts/prereleases and existing paths, and never stages, commits, pushes, deletes, or publishes. Review hashes and add the files to `release/` through a pull request. Never replace historical archive files.

## Release Evidence

Record:

- approved commit and tag;
- CI/audit runs;
- Dev/RC acceptance results;
- installer hashes and signature verification;
- schema version and pre-migration backup plan;
- macOS signing/notarization status;
- owner preparation and publication approvals;
- rollback compatibility and known limitations.
