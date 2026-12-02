# Private Development Distribution

## Status

Private development distribution and automatic Dev updates are **BLOCKED** pending owner approval and external configuration. The current public repository and its Actions artifacts do not satisfy owner-only distribution: artifacts require GitHub sign-in but are available to other authenticated GitHub users.

Until the private channel is configured and verified, SessionDock Dev keeps the updater plugin disabled and uses manually installed Actions artifacts. Never point Dev at a public unsigned feed or reuse the Stable updater key as a workaround.

## Recommended Design

Use a dedicated private GitHub repository containing only development release manifests and binaries. Keep source development on `develop` in this repository unless the source itself must also become private; a public `develop` branch does not protect source code.

The private channel must have all of these independent controls:

- A dedicated Dev updater signing key pair. The private key exists only in a protected `development-distribution` GitHub Environment; the Dev public key is compiled only into Dev updater builds.
- A fine-grained publication token scoped to `Contents: write` on the private distribution repository only. It must not access the production repository or production releases.
- A read-only user credential scoped to `Contents: read` on the private distribution repository. SessionDock Dev stores it in the `sessiondock-dev` OS-vault namespace and the Rust backend applies it as an authorization header. It must never enter frontend persistence, logs, URLs, SQLite, or binaries.
- Signed updater artifacts and manifests. Operating-system code signing/notarization remains separate from Tauri updater signing.
- Immutable prerelease versions and assets. A failed or partial build must never update the latest approved Dev manifest.
- Concurrency controls that prevent an older build from replacing a newer manifest.

A private GitHub repository does not provide a stable anonymous download URL. The updater must fetch both the manifest and selected asset through authenticated backend requests and verify the Dev signature before installation.

## Owner Approval And Setup

Do not perform these external actions without explicit owner approval:

1. Create a private repository such as `SessionDock-Dev-Distribution` with Releases enabled and no production source or secrets.
2. Create a `development-distribution` Environment in the source repository. Restrict it to `develop` and require the owner's approval if every publication should be individually authorized.
3. Generate a new Tauri updater key pair dedicated to Dev. Store the private key and password as Environment secrets named `TAURI_DEV_SIGNING_PRIVATE_KEY` and `TAURI_DEV_SIGNING_PRIVATE_KEY_PASSWORD`.
4. Store the private distribution repository name as Environment variable `DEV_DISTRIBUTION_REPOSITORY`.
5. Create a fine-grained publication token scoped only to the private repository and store it as `DEV_DISTRIBUTION_TOKEN` in the Environment.
6. Choose the tester-authentication method. The recommended initial method is a fine-grained read-only token entered explicitly in SessionDock Dev and stored in its OS vault. Revoke and rotate it independently of publication credentials.
7. Configure retention and repository access for explicitly authorized testers only.

Never place token values, private keys, passwords, or authenticated asset URLs in repository variables, source files, workflow output, documentation, or application binaries.

## Implementation Gate

After the owner approves and creates the private repository, implement and verify these items on `develop` before enabling updates:

1. Add a separate `dev-updater` Cargo feature that includes the updater plugin only for private-channel Dev builds.
2. Add narrow Rust commands for storing/removing the read credential in `sessiondock-dev`, authenticated update checks, verified download/install, and structured status errors.
3. Keep authorization headers entirely in Rust and redact HTTP/authentication failures.
4. Generate the Dev endpoint and public key configuration during CI from non-secret repository identity plus the Dev public key. Never inherit Stable updater configuration.
5. Build Windows x64 and macOS Apple Silicon updater packages with the full prerelease version and Dev-only key.
6. Publish only after tests, package identity checks, checksums, signatures, and manifest ordering checks pass.
7. Add manual **Check for Dev Updates** UI and require confirmation before download, install, session closure, or restart.
8. Test invalid signature, corrupted package, expired/revoked authorization, cross-channel manifest, network failure, active sessions, data preservation, and out-of-order publication.

Do not enable the `dev-updater` feature or update UI until all tests pass against the private repository.

## Manual Fallback

The persistent workflow entry point is:

`https://github.com/nshitritIntel/SessionDock/actions/workflows/dev-build.yml`

Open the latest successful run, download the platform-specific artifact, verify the included SHA-256 file, extract it, and install it over SessionDock Dev. Artifacts expire after 30 days. Workflow pages are persistent; individual artifact URLs are not.

Because this repository is public, the current fallback is suitable only for non-confidential builds containing no credentials, customer data, databases, logs, private keys, or proprietary test fixtures. Use local builds if even temporary public artifact availability is unacceptable.
