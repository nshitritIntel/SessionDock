# Private Development Distribution

## Status

Private development distribution is **CONFIGURED BUT NOT YET ACTIVATED**. The owner approved the architecture, and the dedicated private `nshitritIntel/SessionDock-Dev-Releases` repository, `development-distribution` Environment, `develop` deployment restriction, owner reviewer, dedicated Dev signing key, public variables, and protected secrets are configured.

The code and manual publication workflow are implemented, but no private updater release or two-version installation test has completed. Normal Dev builds therefore keep the updater disabled and use manually installed Actions artifacts. Never point Dev at a public unsigned feed or reuse the Stable updater key as a workaround.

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

Completed on 2026-12-03:

- Created private repository `nshitritIntel/SessionDock-Dev-Releases` with issues and wiki disabled.
- Initialized its non-sensitive `main` branch so immutable release tags can be created.
- Created protected Environment `development-distribution`, restricted it to `develop`, and configured the owner reviewer.
- Generated a dedicated password-protected Dev updater key outside the repository with user-only filesystem permissions.
- Configured repository variables `DEV_DISTRIBUTION_REPOSITORY` and `TAURI_DEV_SIGNING_PUBLIC_KEY`.
- Configured Environment secrets `TAURI_DEV_SIGNING_PRIVATE_KEY`, `TAURI_DEV_SIGNING_PRIVATE_KEY_PASSWORD`, and `DEV_DISTRIBUTION_TOKEN`.
- Validated that the fine-grained publication token has write access to the private distribution repository.

Do not repeat or alter these external actions without explicit owner approval:

1. Create a private repository such as `SessionDock-Dev-Distribution` with Releases enabled and no production source or secrets.
2. Create a `development-distribution` Environment in the source repository. Restrict it to `develop` and require the owner's approval if every publication should be individually authorized.
3. Generate a new Tauri updater key pair dedicated to Dev. Store the private key and password as Environment secrets named `TAURI_DEV_SIGNING_PRIVATE_KEY` and `TAURI_DEV_SIGNING_PRIVATE_KEY_PASSWORD`.
4. Store the private distribution repository name as Environment variable `DEV_DISTRIBUTION_REPOSITORY`.
5. Create a fine-grained publication token scoped only to the private repository and store it as `DEV_DISTRIBUTION_TOKEN` in the Environment.
6. Choose the tester-authentication method. The recommended initial method is a fine-grained read-only token entered explicitly in SessionDock Dev and stored in its OS vault. Revoke and rotate it independently of publication credentials.
7. Configure retention and repository access for explicitly authorized testers only.

Never place token values, private keys, passwords, or authenticated asset URLs in repository variables, source files, workflow output, documentation, or application binaries.

## Implementation Gate

Implemented on `develop`:

1. A separate `dev-updater` Cargo feature includes the updater plugin only for private-channel Dev builds.
2. Narrow Rust commands store/remove the read credential in `sessiondock-dev`, perform authenticated checks, and use Tauri's signed native download/install path.
3. Authorization headers remain in Rust, secret-bearing buffers are zeroized, and network/authentication errors are redacted.
4. The dedicated Dev public key is injected at compile time; the endpoint, repository, key, and feature never inherit Stable trust.
5. The manual Windows workflow validates code, identity, checksums, signature, manifest, and monotonic version ordering before publication.
6. The Dev-only Settings UI requires an explicit check and install/restart confirmation, including an active-session warning.

Still required before declaring the private updater operational:

1. Commit and push the implementation to `develop`.
2. Publish the first updater-enabled Windows release through the protected workflow.
3. Install an older updater-enabled Dev package and update to a newer signed package.
4. Execute invalid signature, corrupted package, expired/revoked authorization, cross-channel manifest, network failure, active-session, data-preservation, and out-of-order publication tests.
5. Add macOS only after its signing, notarization, and physical-device gates are available.

Do not enable the `dev-updater` feature or update UI until all tests pass against the private repository.

## Manual Fallback

The persistent workflow entry point is:

`https://github.com/nshitritIntel/SessionDock/actions/workflows/dev-build.yml`

Open the latest successful run, download the platform-specific artifact, verify the included SHA-256 file, extract it, and install it over SessionDock Dev. Artifacts expire after 30 days. Workflow pages are persistent; individual artifact URLs are not.

Because this repository is public, the current fallback is suitable only for non-confidential builds containing no credentials, customer data, databases, logs, private keys, or proprietary test fixtures. Use local builds if even temporary public artifact availability is unacceptable.
