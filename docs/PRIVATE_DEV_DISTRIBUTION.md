# Private Development Distribution

## Status

Private development distribution is **ACTIVATED; END-TO-END UPDATE TEST IN PROGRESS**. The owner approved the architecture, and the dedicated private `nshitritIntel/SessionDock-Dev-Releases` repository, `development-distribution` Environment, `develop` deployment restriction, owner reviewer, dedicated Dev signing key, public variables, and protected secrets are configured.

Signed private releases through `2.1.3-dev.15` were published. `dev.8`, `dev.10`, `dev.12`, and the edition-aware worker bridge `dev.14` were installed successfully on Windows. `dev.14` retained the saved token and discovered `dev.15` through the authenticated private API, but Tauri rejected installation before NSIS launch because the CLI 2.11.4 signature did not bind the announced app version. Tauri CLI 2.13.0 is now pinned, and publication cryptographically verifies the installer plus exact signed Dev version with the same Minisign library as the updater. An ephemeral-key test accepted the valid pair and rejected tampered bytes and a mismatched version. A newly published target is still required for end-to-end acceptance. Normal Dev builds remain updater-disabled. Never point Dev at a public unsigned feed, reuse the Stable updater key, or disable signed-version validation as a workaround.

## Recommended Design

Use a dedicated private GitHub repository containing only development release manifests and binaries. Keep source development on `develop` in this repository unless the source itself must also become private; a public `develop` branch does not protect source code.

The private channel must have all of these independent controls:

- A dedicated Dev updater signing key pair. The private key exists only in a protected `development-distribution` GitHub Environment; the Dev public key is compiled only into Dev updater builds.
- A fine-grained publication token scoped to `Contents: write` on the private distribution repository only. It must not access the production repository or production releases.
- A read-only user credential scoped to `Contents: read` on the private distribution repository. SessionDock Dev stores it in the `sessiondock-dev` OS-vault namespace and the Rust backend applies it as an authorization header. It must never enter frontend persistence, logs, URLs, SQLite, or binaries.
- Signed updater artifacts and manifests. Operating-system code signing/notarization remains separate from Tauri updater signing.
- Immutable prerelease versions and assets. A failed or partial build must never update the latest approved Dev manifest.
- Concurrency controls that prevent an older build from replacing a newer manifest.

A private GitHub repository does not provide a stable anonymous download URL, and its browser download routes reject bearer-token access. The Rust backend must fetch the latest release metadata through GitHub's authenticated API, resolve the manifest and installer asset IDs, download the manifest through the asset API, and replace only its in-memory installer URL with the authenticated installer asset API URL. Tauri still verifies the signed version and package before installation.

On Windows, updater-enabled Dev builds must resolve PAC/WPAD settings against the private release API before creating the Rust HTTP client. Updater-disabled Dev builds must not configure an update proxy, and Stable must continue resolving against only its production feed.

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
5. The manual Windows workflow validates code, identity, checksums, cryptographic signature, exact signed version, manifest, and monotonic version ordering before publication.
6. The Dev-only Settings UI requires an explicit check and install/restart confirmation, including an active-session warning.

Still required before declaring the private updater operational:

1. Publish a package with an exact version-bound updater signature.
2. Update to it through the installed `dev.14` bridge package and verify restart plus installed version.
3. Execute invalid signature, corrupted package, expired/revoked authorization, cross-channel manifest, network failure, active-session, data-preservation, and out-of-order publication tests.
4. Add macOS only after its signing, notarization, and physical-device gates are available.

Do not enable the `dev-updater` feature or update UI until all tests pass against the private repository.

## Manual Fallback

The persistent workflow entry point is:

`https://github.com/nshitritIntel/SessionDock/actions/workflows/dev-build.yml`

Open the latest successful run, download the platform-specific artifact, verify the included SHA-256 file, extract it, and install it over SessionDock Dev. Artifacts expire after 30 days. Workflow pages are persistent; individual artifact URLs are not.

Because this repository is public, the current fallback is suitable only for non-confidential builds containing no credentials, customer data, databases, logs, private keys, or proprietary test fixtures. Use local builds if even temporary public artifact availability is unacceptable.
