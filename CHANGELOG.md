# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.1.3]

### Added

- Add an independently installable SessionDock Dev edition with isolated application identity, data, WebView persistence, credentials, logs, window labeling, and manual Actions artifacts
- Add pre-migration SQLite backups, newer-schema rejection, Stable/Dev acceptance procedures, and documented recovery steps
- Add permanent production-safety agent instructions and development, architecture, release, and rollback documentation
- Add traceable Dev build information, generated prerelease package metadata, SHA-256 files, and 30-day artifact retention
- Add a feature-gated private Dev updater with OS-vault token storage, authenticated backend requests, strict prerelease ordering, separate signing trust, and explicit install approval
- Add a protected manual workflow for immutable signed Windows Dev updates in the dedicated private distribution repository
- Add actionable device notes with search, priorities, due dates, pinning, completion state, and secret-free backup/restore support
- Add an offline release-notification center with exact-version, edition-isolated read state
- Add a read-only NetBox inventory workspace with HTTPS device discovery, search, source verification, Quick Connect, and local SSH-session import
- Store NetBox API tokens only in the edition-scoped operating-system vault while retaining non-secret source metadata in SQLite

### Changed

- Keep discovered Inventory devices out of Unfiled without removing them from workspace tools or Recent.

- Include NetBox targets in Device Notes, Recent, and workspace connection pickers without a saved profile. Show labeled note priorities in Inventory and announce NetBox in the Dev release notes.
- Select the Dev badge explicitly for the native Windows executable and running main window.

- Separate owner-approved production draft preparation from final publication and require protected GitHub Environments for both production stages
- Keep `master` as the authoritative production branch until an owner-approved migration, and align production ancestry checks with the verified branch
- Run CI across `master`, reserved future `main`, and integration `develop` while pinning external GitHub Actions to immutable revisions and supported action runtimes
- Preserve published Windows installers and signatures in the committed `release/` archive through reviewed pull requests
- Resolve private Dev releases and assets through GitHub's authenticated API because private browser download URLs reject bearer tokens
- Describe a saved private Dev token without claiming repository connectivity before a successful update check
- Pin Tauri CLI 2.13.0 so updater signatures bind each package to its exact Dev version
- Complete an authenticated, version-bound Windows Dev update while preserving the separately installed Stable product

### Fixed

- Prevent duplicate terminal paste and retry resolved SSH addresses through the handshake without changing the trusted hostname.
- Restore configured Inventory targets on Stable startup and scope the Stable Windows updater's discovered proxy to update requests.

- Restore the original Dev icons in the application bundle and sidebar without changing Stable branding
- Keep the Windows Dev updater's proxy scoped to update requests and distinguish recognized NetBox denial reasons from unclassified gateway or API responses
- Normalize full `Bearer` or `Token` authorization values copied from NetBox while preserving raw token support
- Distinguish rejected NetBox credentials from missing device-view permission using a redacted read-only authentication check
- Authenticate NetBox v2 `nbt_` API tokens with the required bearer scheme while preserving legacy token support
- Resolve Windows PAC/WPAD proxy settings for updater-enabled Dev builds before contacting the private GitHub release API
- Validate monitor worker startup and update shutdown against the current edition's isolated application data directory
- Report private updater signature, download, and installation failures as distinct redacted stages

### Security

- Exclude the production updater and production signing credentials from Dev builds, clear inherited production updater trust, isolate the Dev OS-vault service, and refuse release artifact replacement
- Patch the development-only `ws` dependency to remove the unbounded automatic-pong denial-of-service advisory
- Enforce immutable action pins, read-only Dev permissions, manual production triggers, and the single authorized publication path in CI
- Keep Dev update credentials out of frontend state, logs, SQLite, URLs, and binaries; reject missing authorization, Stable/RC versions, replay, downgrade, and mismatched install requests
- Bound and validate private release metadata, require one manifest and Windows installer asset, and rewrite only the in-memory installer URL to the authenticated asset API
- Reject publication when the signed updater artifact's trusted comment does not contain the exact manifest version
- Restrict NetBox integrations to a fixed GET-only device endpoint with HTTPS enforcement, disabled redirects, bounded inputs and responses, redacted errors, and backend-only token handling

## [2.1.2] - 2026-12-01

### Fixed

- Normalize bare line feeds in Secure Vault Command output so each line begins at the first terminal column

## [2.1.1] - 2026-11-30

### Fixed

- Prevent entire-device Network Health samples with unavailable CPU, memory, or uptime metrics from crashing the React view and leaving an empty application window
- Keep the workspace shell available when an individual view fails to render and provide a localized action to return home without changing saved data or active connections

## [2.1.0] - 2026-11-30

### Added

- Add draggable, keyboard-adjustable nested terminal split dividers while preserving one mounted terminal and backend connection per session
- Add an inline secure vault command composer that reuses the existing backend-only inspect, acknowledge, execute, redact, and zeroize flow
- Add entire-device Network Health monitoring for Arista EOS and Cisco IOS/IOS-XE with CPU, memory, uptime, temperature, fan, power-supply, resource-trend, and incident views
- Add configurable CPU and memory warning/critical thresholds with recovery hysteresis and reliable uptime-decrease reboot detection

### Changed

- Allow one device monitor plus multiple interface monitors per saved session and provider without discarding existing monitor history during migration
- Report unsupported device metrics as unavailable and preserve successful metrics when another provider command is unsupported
- Derive stale monitor state as Unknown after the larger of two polling intervals or two minutes
- Publish Windows releases from GitHub Actions without waiting for macOS packaging, and stop retaining installer binaries in the repository or local release folders

### Fixed

- Restore exactly-once native `Ctrl+V` paste on Windows/Linux and `Cmd+V` on macOS, including multiline, Unicode, and special-character clipboard content
- Evaluate interface error and discard health from counter increases instead of cumulative lifetime totals, and resolve warnings after counters stabilize
- Preserve monitor scheduler state while upgrading the monitoring schema

### Security

- Keep all entire-device commands provider-owned, read-only, and bounded; validate scopes and thresholds before persistence and separate collection failures from hardware incidents
- Reject ambiguous vault references inside double quotes, preserve escaped and single-quoted references literally, and fail closed when a resolved username or password is empty

## [2.0.11] - 2026-11-30

### Fixed

- Bound update checks and installer downloads so transient proxy or release-CDN stalls return an actionable retry error instead of remaining at zero percent indefinitely
- Force a blocked Network Health worker to release the application binary after a graceful shutdown window so installation can continue
- Show a connecting state until the updater receives the first installer bytes, then switch to measured download progress

## [2.0.10] - 2026-11-29

### Added

- Add highlighted terminal-search results with current/total counts and next/previous navigation
- Add per-target raw-output copying to MultiExec
- Add backend-only secure vault command references for credential usernames and passwords, including quoted profile names and explicit remote argument-exposure acknowledgement

### Changed

- Make split panes arrange existing terminal sessions while preserving exactly one mounted terminal and backend connection per session
- Show durable queued and running state for Network Health manual checks and report their persisted outcome

### Fixed

- Prevent `Ctrl+V` from being handled by both SessionDock and xterm.js
- Preserve newer **Run Now** requests queued during an active check and acknowledge requests only after sample persistence succeeds
- Route reconnect, tunnel, MultiExec, and Active Connections actions through stable terminal connection IDs instead of visual pane IDs

### Security

- Resolve vault references exclusively in Rust, safely quote remote shell values, bound execution and output, redact exact password echoes on a best-effort basis, and zeroize secret-bearing buffers on success and controlled error paths

## [2.0.9] - 2026-11-23

### Changed

- Show separate download, background-monitor shutdown, and install/restart phases during automatic updates

### Fixed

- Make the verified Windows updater installer the sole owner of application restart instead of relying on unreachable post-install relaunch code
- Stop presenting post-download updater work as a download stuck at 100 percent

## [2.0.7] - 2026-11-23

### Changed

- Queue **Run Now** requests durably and return control to the Network Health workspace without waiting for SSH collection
- Schedule recurring checks from their start time so collection duration does not extend the configured interval

### Fixed

- Continue polling for due monitors while earlier SSH checks are running instead of waiting for each active batch to finish
- Preserve queued manual checks during per-session lease contention and consume them only when collection can begin

## [2.0.6] - 2026-11-23

### Added

- Add provider-owned Cisco IOS and IOS-XE interface monitoring alongside Arista EOS
- Add automatic Network Health refresh, editable 30-second-to-1-hour sampling intervals, copyable retained output, and incident unacknowledgment

### Changed

- Search the available Arista log history with `show logging | grep <INTERFACE>`
- Run due monitors concurrently across up to four different saved sessions while serializing checks for each session

### Fixed

- Prevent scheduled and manual checks from opening overlapping SSH connections to the same saved session
- Retry transient SSH transport and key-exchange failures with bounded exponential backoff and jitter while preserving host-key and authentication checks
- Refresh automatically collected samples without requiring **Run Now** and reduce scheduler interval drift to approximately one second
- Treat zero and unavailable counters distinctly from nonzero interface errors and preserve prior samples when collection fails
- Wait briefly for concurrent SQLite writes instead of failing immediately under monitor and UI activity

### Security

- Keep all monitoring commands provider-owned and read-only, with bounded interface-name validation before substitution
- Continue rejecting unknown monitoring platforms rather than executing generic or user-supplied commands
- Upgrade transitive `cookie` and `url` dependencies to versions that address the current RustSec advisories

## [2.0.5] - 2026-11-22

### Added

- Let the VNC credential prompt use a saved password profile or manually entered username and password

### Fixed

- Use both the username and password from an assigned credential profile during automatic VNC authentication
- Report missing keyring secrets without sending partial credentials

### Security

- Resolve saved VNC passwords from the operating-system keyring only when connecting, without retaining them in component state

## [2.0.4] - 2026-11-19

### Added

- Add embedded RealVNC RA2 and RA2_256 authentication with full-session authenticated AES-EAX encryption
- Prefer RA2_256 when a RealVNC server offers both encrypted RSA-AES security types

### Fixed

- Correct the RFB security type mapping to use `129` for RA2_256 and `130` for RA2ne_256 while leaving unknown proprietary types unlabeled
- Preserve encrypted record ordering and AES-EAX counters across authentication and the desktop session, including fragmented WebSocket records

### Security

- Close the embedded connection on malformed records or authentication-tag failures without retrying plaintext or RA2ne
- Retain explicit RSA server-key approval, bounded encrypted buffering, downgrade blocking, and the external RealVNC Viewer fallback

## [2.0.3] - 2026-11-19

### Added

- Add metadata-only RFB diagnostics for protocol version, advertised security types, selected security type, and connection stage
- Add actionable VNC errors for DNS, TCP refusal and timeout, proxy handshake, protocol, authentication, encryption, unsupported security, and remote disconnect failures
- Require explicit per-connection approval of the SHA-256 RSA server-key fingerprint when noVNC requests server verification

### Fixed

- Publish updater manifests with public release-download URLs instead of GitHub API asset URLs that reject unauthenticated downloads
- Preserve authentication failures instead of replacing them with a generic unexpected-disconnect message
- Close active TCP and WebSocket bridge tasks when their owning VNC proxy stops
- Prevent rejected local WebSocket requests from consuming the verified remote TCP connection

### Security

- Block noVNC from skipping advertised encrypted RealVNC RA2 or RA2_256 modes in favor of unencrypted RA2ne
- Keep RFB diagnostics limited to bounded handshake metadata; authentication payloads, credentials, and framebuffer data are neither retained nor logged
- Bound embedded VNC proxy concurrency and malformed handshake metadata while preserving loopback binding, origin checks, and session tokens
- Identify RealVNC `SystemAuth + AlwaysOn` as unsupported by the embedded noVNC engine and offer the compatible external viewer without changing server security settings

## [2.0.2] - 2026-11-19

### Changed

- Scope every new Arista Network Health monitor to one explicit interface and collect only that interface's JSON state plus matching recent log lines
- Show interface scope, error and log counts, retained raw sample output, and a clear explanation of baseline snapshots in Network Health
- Pause legacy whole-switch monitors during migration; recreate them with an explicit interface to resume monitoring

### Fixed

- Open and resolve incidents for nonzero interface error or discard counters in addition to link-down state
- Move remote SFTP files and folders into remote folders by drag and drop, including the Windows WebView2 drag fallback
- Use the current saved VNC host and port when reconnecting an already-open or restored tab after editing its session
- Resolve Windows updater proxy settings against the current SessionDock GitHub release endpoint

### Security

- Validate and bound interface names before constructing fixed read-only EOS commands, rejecting separators, option-like values, and traversal-like tokens
- Keep remote SFTP moves behind the existing normalized-path rename IPC and reject directory self or descendant moves

## [2.0.1] - 2026-11-18

### Fixed

- Report DNS, TCP refusal, and connection timeout failures before opening the integrated VNC viewer instead of showing a generic unexpected-disconnect message
- Reuse the verified VNC TCP connection for the initial noVNC bridge session

## [2.0.0] - 2026-11-17

### Added

- Add persistent Arista EOS interface monitoring through trusted saved SSH sessions and a fixed provider-owned JSON command
- Add the Network Health workspace with status rollups, retained samples, incident acknowledgement, copied baselines, comparisons, and maintenance windows
- Add native incident notifications with occurrence deduplication, a one-hour cooldown, and maintenance suppression
- Add an integrated noVNC workspace through a tokenized loopback WebSocket bridge, with scaling, view-only mode, reconnect controls, and an external RealVNC fallback
- Add a detached, lock-protected monitor worker that continues after the main window exits

### Changed

- Download updates before gracefully stopping the monitor worker, then restart monitoring if installation fails
- Publish this release for Windows x64 first; macOS ARM64 remains deferred until Apple signing, notarization, and physical-device validation are complete
- Update frontend and Rust dependency locks, including patched Vitest, Vite, SQLite, compression, and QUIC transitive dependencies

### Fixed

- Persist failed monitor executions and execution incidents instead of silently dropping failed runs
- Preserve baseline snapshots independently of sample retention
- Use the correct jump-session relationship while resolving monitored SSH routes
- Clear quick-connect VNC passwords after noVNC receives them

### Security

- Restrict the VNC bridge to loopback, an unguessable path token, approved SessionDock origins, and binary WebSocket frames
- Add a restrictive main-WebView Content Security Policy for local Tauri IPC, assets, and scoped loopback connections
- Keep monitoring commands backend-allowlisted and prevent credentials or executable command text from entering monitoring storage
- Bundle noVNC attribution and MPL-2.0 source information

## [1.1.3] - 2026-10-28

### Fixed

- Register a standard drag format so Windows WebView2 accepts remote-to-local and local-to-remote SCP/SFTP file drops
- Recover the bounded internal file payload when WebView2 withholds the custom drag format at drop time

### Security

- Keep file paths out of the standard drag data and retain existing backend path validation, overwrite handling, and SCP confirmation
- Update the Tauri updater stack to remove the vulnerable `zip 4.6.1` extraction dependency reported by RUSTSEC-2026-0367, RUSTSEC-2026-0368, and RUSTSEC-2026-0369

## [1.1.2] - 2026-10-28

### Fixed

- Accept validated internal file drops when WebView2 does not expose custom drag types during drag-over
- Upload or download a dragged file into the local or remote directory row under the pointer, while retaining current-directory drops
- Keep Favorites, Recent, All Sessions, and folder views visible when terminal sessions remain open
- Ask which connected SSH device should receive a diagnostic before opening Device Info instead of silently choosing the active session

### Security

- Continue parsing bounded internal drag payloads before transfer requests and keep destination paths behind existing Rust validation, overwrite handling, and SCP confirmation
- Limit diagnostic target selection to currently connected SSH panes and keep provider diagnostics allowlisted by the backend

## [1.1.1] - 2026-10-26

### Added

- Drag individual files between the local and remote Files panes to start SFTP or explicitly confirmed SCP transfers through the existing transfer queue
- Copy diagnostic raw output with a dedicated action while preserving normal mouse and keyboard text selection

### Fixed

- Restore the last successfully opened local directory when a later SCP or SFTP Files panel opens without persisting the remote directory
- Persist bounded diagnostic history locally across application restarts until **Clear finished** is used
- Rehydrate interrupted diagnostic jobs as cancelled instead of displaying stale running state

### Security

- Validate and bound persisted diagnostic records, local paths, and internal drag payloads before use
- Keep drag-and-drop transfers behind the existing Rust path validation, overwrite handling, and SCP upload confirmation
- Compact only the oldest persisted raw output if browser storage reaches its bounded capacity while retaining diagnostic records

## [1.1.0] - 2026-10-22

### Added

- Add an integrated WinSCP-style dual-pane Files workspace with local drives and folders on the left and the connected device on the right
- Navigate local drives and directories and create, rename, or delete local entries without launching an external file-transfer application
- Upload a selected local file or download a selected remote file directly into the current local directory

### Changed

- Keep remote directory browsing on the authenticated SFTP subsystem while allowing explicit SCP single-file transfers for compatible SSH servers
- Reuse the existing streaming transfer queue for dual-pane progress, pause, resume, cancel, retry, staging, and overwrite handling

### Security

- Expose local filesystem operations through narrow path-validated Rust commands instead of broad frontend filesystem access
- Reject local path control characters, unsafe entry names, symlink deletion, recursive deletion, and implicit overwrite

## [1.0.2] - 2026-10-22

### Fixed

- Enable the native Windows Credential Manager backend so password profiles persist across independent vault entries and SSH connections
- Verify every vault write through a fresh operating-system credential entry before saving credential profile metadata

### Security

- Fail credential creation or password replacement immediately when the operating-system vault cannot read back the saved secret
- Remove an unverified vault entry instead of retaining credential metadata that cannot authenticate

Profiles created with v1.0.1 may have metadata but no recoverable vault password. After updating, edit each affected profile and save its password once.

## [1.0.1] - 2026-10-22

### Added

- Edit credential profile names and usernames, replace vault passwords, and explicitly reveal the current password from the edit dialog
- Start an SCP connection for a saved SSH session from its sidebar context menu or session-list action while reusing Quick Connect credential selection

### Fixed

- Reject new password credential profiles without a vault secret and report existing profiles whose saved password is missing
- Apply Quick Connect credentials through the existing camel-case IPC contract and preserve vault secrets during metadata-only credential edits
- Replace the deprecated Arista EOS `show environment all` quick command with `show system environment all`
- Wire startup, close-confirmation, connection-default, language, motion, terminal, and SSH keepalive settings to runtime behavior
- Remove tab-restoration, application-lock, SSH-agent-selection, timeout, and density controls that did not have a safe or supported implementation

### Security

- Retrieve an existing credential secret only after an explicit reveal action and keep it in dialog-local memory
- Continue storing credential secrets exclusively in the operating-system vault; SQLite, exports, logs, and persisted frontend state contain metadata only

## [1.0.0] - 2026-10-21

### Added

- Add compact session deletion actions to sidebar rows and their context menus, with confirmation and dependency-safe backend validation
- Add SCP to Quick Connect as a discoverable SSH-backed transfer mode that opens the Files panel ready for SCP
- Add saved password credential selection to Quick Connect while keeping credential secrets in the OS vault and backend
- Add visible start actions to Transfers, Tunnels, and Diagnostics that open the correct tool on a connected SSH pane
- Add Windows registry serial-port discovery as a fallback to native enumeration, with deduplication and natural COM-port sorting

### Fixed

- Remove the misleading COM3 placeholder when no serial port has been detected
- Route operational workspace start actions to Quick Connect when no SSH pane is connected

## [0.10.0] - 2026-10-21

### Added

- Add native OpenSSH private-key and SSH-agent authentication for saved SSH sessions
- Add OS-vault credential profiles for SSH passwords and encrypted-key passphrases
- Add explicit first-use SSH host-key trust and trusted-host management
- Add native SSH ProxyJump chains with up to five ordered saved jump hosts
- Add integrated SFTP browsing and file management on authenticated SSH and ProxyJump panes
- Add opt-in native SCP single-file transfers for SSH servers without SFTP, including ProxyJump routes and shared transfer controls
- Add streamed upload and download queues with progress, pause, resume, cancel, retry, and explicit overwrite confirmation
- Add the first SSH Tunnel Manager slice with runtime local forwarding, automatic port allocation, and per-pane start/stop controls
- Add runtime SSH remote forwarding with loopback-only server listeners, automatic port allocation, and explicit local targets
- Add runtime SOCKS5 CONNECT forwarding with loopback-only listeners, automatic port allocation, remote-side domain resolution, and pane-owned lifecycle controls
- Add a pane-scoped Command Snippets library with search, create/edit/delete, favorites, categories, vendor metadata, and exact-command insertion without automatic execution
- Add the first Device Intelligence slice with metadata-driven Generic SSH, Linux, and Arista EOS providers plus transparent pane-scoped Quick Commands
- Add structured Linux and Arista EOS diagnostics with pane-scoped progress, cancellation, exit status, and raw output
- Add MultiExec for one-command execution across explicitly selected connected SSH panes with per-target status, cancellation, exit code, and raw output
- Add opt-in SSH, Telnet, and Serial terminal logging to timestamped files in a user-selected local folder with a persistent recording indicator
- Add per-session disabled, retry-once, and automatic reconnect modes with bounded exponential backoff, visible retry state, and cancellation
- Add reusable session groups with many-to-many membership, searchable assignment, and bounded connect-all actions
- Add a searchable Active Connections workspace with pane-level status, focus, reconnect, explicit disconnect, and close controls
- Add a global Transfers workspace with cross-pane progress, filtering, focus, pause, resume, cancel, retry, and bounded runtime history
- Add a global Tunnels workspace with authoritative runtime refresh, forwarding-mode filters, owner-pane focus, stop controls, and live navigation counts
- Add a global Diagnostics workspace with cross-pane status, filtering, owner focus, cancellation, rerun, explicit raw output, and bounded runtime history

### Security

- Remove the unused legacy connection IPC and incomplete SSH/Telnet facades so connection lifecycle commands use only the authenticated, host-key-verified native terminal path
- Enforce SSH host-key verification in the Rust connection path before all authentication methods
- Block changed host keys without one-click replacement and keep private keys and passphrases out of SQLite and exports
- Verify and authenticate every ProxyJump hop independently, reject invalid chains, and bind internal bridges only to loopback
- Normalize SFTP paths, reject unsafe remote names, stage transfers before publish, and cancel pane-owned jobs on disconnect
- Restrict SCP to shell-safe absolute remote file paths, require explicit upload confirmation, and stage local downloads before publish
- Restrict local tunnel listeners to `127.0.0.1`, validate endpoints, and stop pane-owned listeners and channels on disconnect
- Restrict remote tunnel listeners to server-side `127.0.0.1` and cancel server forwarding plus active channels on pane disconnect
- Restrict dynamic SOCKS listeners to client-side `127.0.0.1`, reject unsupported authentication, BIND, UDP, malformed destinations, and stalled handshakes
- Validate snippet identifiers and bounded text fields through typed Rust request payloads, apply edits atomically, and keep insertion separate from command execution
- Keep provider matching local and conservative, expose confidence and metadata source, and never probe or execute Quick Commands automatically
- Resolve diagnostic commands from a fixed Rust allowlist, execute them outside the interactive PTY, and enforce 10-second and 64 KiB limits with pane-close cancellation
- Reclassify MultiExec commands in Rust, default unknown commands to potentially modifying, require strong high-risk confirmation, cap batches at 25 unique targets, and isolate every execution from interactive PTYs
- Keep terminal logging disabled by default, require explicit sensitive-data confirmation, create new local files without overwrite, avoid secret-redaction claims, never upload logs, and flush logs when their pane closes
- Keep automatic reconnect disabled by default, cancel retries after explicit disconnects and trust/authentication failures, and preserve host-key verification on every attempt
- Validate group names and membership identifiers in Rust, update memberships transactionally, and cap connect-all batches at 25 sessions
- Route Active Connections lifecycle controls through pane owners, avoid displaying credentials, and close native terminal resources before removing panes
- Keep transfer paths and retry metadata in non-persisted runtime state, route controls through narrow native commands, and cancel stale active records when their pane closes
- Keep tunnel creation scoped to explicit SSH panes, expose only runtime endpoint metadata globally, and route stop actions through the validated native tunnel manager
- Keep diagnostic commands backend-allowlisted, retain raw results in bounded non-persisted runtime state, and route global cancel or rerun actions through narrow native commands
- Add read-only npm and RustSec dependency audit gates for lockfile changes and weekly advisory checks
- Refresh locked QUIC and TLS dependencies to patched releases for current RustSec denial-of-service and cryptographic advisories
- Refresh certificate verification dependencies for current RustSec trust-store advisories
- Enforce frontend, Rust, and dependency-security gates before publishing signed release artifacts

### Fixed

- Defer xterm fitting while terminal panes are hidden so background connections initialize without zero-dimension rendering errors
- Restore frontend linting with an ESLint 9 flat config and enforce it in CI alongside TypeScript and React hook checks

## [0.9.7] - 2026-10-06

### Added

- Add detected COM port and serial speed selection to saved sessions and Quick Connect

### Fixed

- Connect serial tabs through the native in-process serial backend with persistent baud-rate settings
- Keep forms, home actions, terminal controls, and the sidebar usable in narrow application windows

## [0.9.6] - 2026-08-18

### Fixed

- Keep interactive SSH input responsive by avoiding a blocking flush after every keystroke

## [0.9.5] - 2026-08-18

### Fixed

- Prevent SSH sessions from freezing when writes, terminal resizes, or disconnects wait on a stalled transport
- Preserve ordered terminal input while nonblocking SSH writes retry without stopping incoming output

## [0.9.4] - 2026-08-10

### Fixed

- Keep SSH sessions active when an optional keepalive message cannot be sent, while continuing to detect real channel and socket closure
- Reset terminal modes, viewport, and scrollback after the old connection closes so reconnect starts with a fresh terminal

## [0.9.3] - 2026-08-10

### Added

- Disconnect the active terminal connection explicitly with Ctrl+Q while keeping its tab available for reconnection

### Fixed

- Keep SSH sessions connected when libssh2 reports a nonblocking `transport read` polling condition
- Copy selected terminal text to the native OS clipboard so it can be pasted into other applications
- Make terminal right-click copy selected text and paste only when no text is selected

## [0.9.2] - 2026-08-06

### Changed

- Open VNC connections through RealVNC Viewer Address Book entries so credentials remembered on the first connection are reused automatically

## [0.9.1] - 2026-08-06

### Added

- Add VNC as a standalone saved and Quick Connect protocol with a default port of 5900
- Open VNC desktops in RealVNC Viewer without placing credentials in process arguments

### Changed

- Keep VNC configuration separate from browser-based BMC / KVM sessions

### Fixed

- Prevent legacy BMC VNC settings from falling through to an HTTPS WebView

## [0.9.0] - 2026-08-06

### Added

- Split SSH and Telnet terminals right or down into mixed layouts of up to four independent panes
- Copy selected terminal text with Ctrl+C and paste clipboard text with Ctrl+V or right-click

### Changed

- Show BMC sessions with a sky-blue protocol indicator in the sidebar

### Fixed

- Erase masked password characters correctly with Backspace
- Retry short-lived SSH `transport read` failures instead of disconnecting immediately
- Reconnect a closed terminal by pressing Enter and make the tab-bar reconnect control functional
- Resize the remote PTY after connecting so wide switch output uses the actual terminal width instead of wrapping at 80 columns
- Keep bare Ctrl+C available as the remote interrupt signal when no terminal text is selected

## [0.8.3] - 2026-08-05

### Changed

- Increase secondary and muted text contrast in light and dark modes
- Give closed folders a distinct burnished-amber icon color

### Fixed

- Show previously connected sessions in newest-first order in the Recent tab

## [0.8.2] - 2026-08-05

### Fixed

- Resolve Windows PAC/WPAD proxy settings before checking for or downloading updates

## [0.8.1] - 2026-08-05

### Fixed

- Keep nested folders collapsed when a parent folder is closed and reopened

## [0.8.0] - 2026-08-05

### Added

- Signed in-app updates with automatic checks, download progress, active-session warnings, installation, and restart
- Resizable sidebar with persisted width and keyboard controls
- Right-click session editing from the folder tree and session lists
- Folder hierarchy and session placement preservation in JSON and CSV export/import

### Changed

- CSV exports now include backward-compatible folder and parent records
- Release automation now produces signed Windows updater artifacts and `latest.json`

### Fixed

- Prevent transient zero-byte SSH reads from being treated as disconnections
- Enable configured SSH keepalives and report remote EOF, exit status, transport errors, and keepalive failures
- Remove stale SSH connections and restore nonblocking mode after write failures
- Guard native Tauri IPC in browser previews with an actionable desktop-runtime message
- Preserve BMC protocol and metadata during import

### Security

- Verify updater packages with an embedded public key while keeping signing credentials outside Git
- Continue excluding credentials and sensitive BMC URL parameters from exported data

## [0.7.0] - 2026-08-03

### Added

- Saved and Quick Connect BMC / KVM over IP sessions with Dell iDRAC, HPE iLO, Lenovo XClarity, and Supermicro presets
- Restricted native child WebViews with per-tab lifecycle, native bounds, external-browser mode, reload controls, and cookie policy
- HTTP(S) reachability and Redfish diagnostics with structured status and latency results
- BMC server, serial, site, and rack metadata in SQLite FTS search and credential-free JSON/CSV import/export
- English and Hebrew BMC configuration strings

### Security

- Scope privileged Tauri capabilities to the main application WebView so remote BMC pages receive no SessionDock IPC permissions
- Deny BMC popup creation, restrict navigation to HTTP(S), reject embedded URL credentials, and disable devtools
- Omit token-, ticket-, password-, and session-bearing console URLs from persistence and exports
- Keep embedded certificate validation enabled; diagnostic TLS exceptions are isolated to their individual HTTP client

## [0.6.2] - 2026-08-03

### Fixed

- Save JSON/CSV exports, folder exports, and encrypted backups to the user-selected path
- Read JSON/CSV imports and encrypted backups reliably from native Open dialogs
- Flush completed file writes before reporting a successful save

## [0.6.1] - 2026-08-03

### Added

- New SessionDock logo across the application header, browser favicon, executable, and installer
- Folder context action to create a nested folder with the clicked folder preselected as its parent

## [0.6.0] - 2026-08-03

### Added

- Native Windows Open/Save dialogs for JSON and CSV session import/export
- Password-encrypted AES-GCM backup creation and restore
- Folder right-click menu for scoped session creation, rename, subtree export, and deletion
- Permanent Unfiled session area with pointer-based drag and drop

### Fixed

- Persist sessions and folders to SQLite and restore them at application startup
- Persist session edits, deletion, folder assignment, folder moves, and folder deletion
- Show unfiled sessions in the Sidebar and open saved sessions from the folder tree
- Update the About version from synchronized Tauri package metadata

### Added

- Initial project scaffold with Tauri 2 + React + TypeScript
- SQLite database with FTS5 full-text search
- Session CRUD operations
- Folder management with nesting
- Credential vault abstraction (Windows Credential Manager / macOS Keychain)
- Dark theme UI shell
- Sidebar navigation
- Terminal tab system
- Command palette (Ctrl+K)
- i18n support (English + Hebrew)
- Serial port listing
