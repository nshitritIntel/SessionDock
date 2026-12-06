<img src="public/icon-48.png" alt="SessionDock logo" width="48" height="48">

# SessionDock

A modern desktop application for managing SSH, Telnet, Serial, BMC, and VNC remote sessions.

Built for network engineers, data-center technicians, system administrators, and IT professionals who manage hundreds or thousands of network devices.

![Version](https://img.shields.io/badge/version-2.1.3-blue)
![Platform](https://img.shields.io/badge/release-Windows%20x64-lightgrey)
![License](https://img.shields.io/badge/license-MIT-green)

## Development Builds

Development work and installers are isolated on `develop`. Open the persistent [SessionDock Dev Build workflow](https://github.com/nshitritIntel/SessionDock/actions/workflows/dev-build.yml), select the latest successful run, and download the Windows x64 artifact from **Artifacts**. Verify the included SHA-256 file before installation. Artifacts expire after 30 days; individual artifact URLs are not permanent.

Public Actions artifacts are not confidential. Private signed Dev updates use a separate feed and signing key; see [Private Development Distribution](docs/PRIVATE_DEV_DISTRIBUTION.md). Stable never installs Dev artifacts.

## Current release highlights

### What's new in 2.1.3

- **NetBox Inventory:** configure a read-only HTTPS source, verify connectivity, search devices, connect over SSH, or import a saved profile. Both legacy and v2 tokens are supported and stored in the OS credential vault. See [NetBox setup and troubleshooting](docs/NETBOX_INTEGRATION.md).
- **Device Notes:** search, pin, complete, prioritize, and set due dates on notes for saved or Inventory devices. Inventory shows labeled priorities for open notes, including red for High.
- **Workspace tools:** use Inventory targets in Diagnostics, Transfers, and Tunnels through an authenticated SSH connection without importing them. For unattended Network Health monitoring, import a saved SSH profile and configure non-interactive authentication. Recent remembers opened devices across restarts; Unfiled contains only saved profiles without a folder.
- **Quick Connect and terminals:** set a default username and credential profile, paste once per shortcut, and retry resolved SSH addresses through the handshake while preserving host identity checks.
- **What's New:** the release bell shows bundled English or Hebrew notes offline and remembers which version you read.

Existing Stable installations use **Check for updates** once the signed Windows release is published. Dev data and credentials remain separate; configure your NetBox source in Stable. The first launch backs up an existing older database before migrating to schema 17. Do not use an older binary with the migrated database; see [rollback and recovery](ROLLBACK.md).

### Existing capabilities

- Persistent Arista EOS and Cisco IOS/IOS-XE interface monitoring provides retained samples, reversible incident acknowledgement, baselines, comparisons, maintenance windows, and native alerts.
- Integrated noVNC sessions include encrypted RealVNC RA2 and RA2_256 support through a pinned MPL-2.0 fork, with explicit server-key approval and an external RealVNC Viewer fallback.
- Saved VNC credential profiles resolve secrets from the operating-system keyring only when connecting; manual credentials remain available.
- Signed updater manifests use public release-download URLs and retain current and previous Windows installers.
- Windows x64 is the published binary platform. CI compiles and tests on Windows and macOS 15; macOS ARM64 distribution remains deferred pending Apple signing, notarization, and device validation.

> **v1.0.1 credential repair:** passwords created with v1.0.1 were not persisted and cannot be recovered. After updating, edit each affected credential profile and save its password once.

## Features

### Connections and terminal

- **Native embedded SSH** - SSH runs in-process through libssh2; SessionDock does not wrap `ssh.exe`, Command Prompt, or PowerShell.
- **SSH authentication** - Supports password, keyboard-interactive, OpenSSH private-key, and SSH-agent authentication through native libssh2 APIs.
- **SSH host trust** - Requires explicit fingerprint approval for new hosts and blocks changed keys until the saved trust entry is reviewed and removed.
- **SSH jump hosts** - Route saved SSH sessions through an ordered chain of up to five credential-ready bastions using native libssh2 `direct-tcpip` channels.
- **Dual-pane file workspace** - Browse local drives and the connected device side by side, manage entries in either pane, drop individual files into the current or a specific destination folder, and restore the last local folder without an external application.
- **Integrated SFTP** - Browse, upload, download, rename, delete, and create directories through the authenticated SSH pane, including ProxyJump routes.
- **SCP compatibility transfers** - Stream single-file uploads and downloads through authenticated SSH and ProxyJump panes when a server does not provide SFTP; SFTP remains the default.
- **Saved-session SCP** - Start SCP from an SSH session's sidebar context menu or session-list action and choose a saved password credential or enter credentials manually.
- **Transfer controls** - Stream files with progress, pause, resume, cancel, and retry controls without buffering entire files in memory.
- **Transfers workspace** - Start a transfer on a connected SSH pane, monitor every in-process SFTP and SCP job across open panes, filter runtime history, focus its owning connection, and control active or failed work globally.
- **SSH local tunnels** - Forward an automatic or chosen `127.0.0.1` port through an authenticated SSH or ProxyJump pane to a remote host and port.
- **SSH remote tunnels** - Request an automatic or chosen server-side `127.0.0.1` port and forward accepted connections back to a local target.
- **SSH dynamic forwarding** - Run a pane-owned SOCKS5 CONNECT proxy on an automatic or chosen local `127.0.0.1` port, including domain requests resolved through the SSH path.
- **Tunnels workspace** - Open the tunnel creator on a connected SSH pane, inspect every active local, remote, and dynamic forward, filter runtime endpoints, focus its owning pane, and stop it from one operational table.
- **Hostname and IP support** - Resolves DNS names, tries all resolved addresses, and reports connection errors by stage.
- **Quick Connect** - Open SSH, SCP, Telnet, Serial, BMC, or VNC without creating a saved session first. SSH and SCP can use a saved password credential or manually entered credentials.
- **NetBox inventory** - Configure HTTPS NetBox sources, search normalized device metadata, open devices in Quick Connect, or import local manual-authentication SSH sessions without granting SessionDock write access to NetBox.
- **BMC / KVM over IP** - Open iDRAC, iLO, XClarity, Supermicro IPMI, and other browser-based management consoles in restricted native child WebViews or the default browser.
- **VNC remote desktop** - Open saved or quick VNC sessions in an integrated noVNC workspace through a tokenized loopback bridge, with RealVNC Viewer available as an external fallback.
- **BMC diagnostics** - Test HTTP(S) reachability, latency, authentication responses, and optional Redfish discovery before connecting.
- **Telnet support** - Connect to legacy network equipment with a clear transport security warning.
- **Serial support** - Detect connected serial ports, merge the Windows serial registry as a discovery fallback, sort COM ports naturally, and configure baud rate, data bits, stop bits, parity, and flow control.
- **Tabbed and resizable split terminal workspace** - Arrange existing terminal sessions into as many as four panes, drag or keyboard-adjust nested dividers, and preserve one backend connection and mounted terminal per session.
- **Active Connections workspace** - Search and filter every underlying connection, inspect protocol, endpoint, and live status, then focus, reconnect, explicitly disconnect, or close it from one operational table.
- **Full terminal interaction** - Raw keyboard input, control sequences, selection-aware copy, native `Ctrl+V`/`Cmd+V` and right-click paste, resize, links, scrolling, and remote output are handled exactly once through xterm.js.
- **Terminal search** - Find text in the active terminal with highlighted matches, active-match emphasis, and a live current/total count.
- **Opt-in terminal logging** - Record raw remote output for SSH, Telnet, or Serial panes to timestamped files in an explicitly selected local folder, with a persistent recording indicator and pane-owned stop/flush behavior.
- **Optional auto reconnect** - Configure saved SSH, Telnet, and Serial sessions to stay disconnected, retry once, or retry automatically with exponential backoff capped at 30 seconds and a visible cancel control.
- **Command snippets** - Create, search, edit, favorite, and categorize reusable commands in a pane-side library; insertion shows and copies the exact command into the SSH terminal without pressing Enter.
- **Device Info and Quick Commands** - Match configured session metadata to conservative Generic SSH, Linux, or Arista EOS providers and expose exact read-only commands for insertion without automatic probing or execution.
- **Structured device diagnostics** - Run provider-specific allowlisted checks in isolated SSH channels with status, exit code, truncation state, and raw stdout/stderr shown beside the terminal.
- **Diagnostics workspace** - Explicitly choose a connected SSH target, monitor allowlisted checks across panes, select or copy raw output, cancel or rerun work, and retain bounded local history until it is explicitly cleared.
- **Vendor-aware interface and device monitoring** - Run provider-owned, read-only checks for one interface or an entire Arista EOS or Cisco IOS/IOS-XE device through trusted saved SSH sessions.
- **Network Health workspace** - Review interface counter deltas or device CPU, memory, uptime, environment sensors, resource trends, stale state, samples, and incidents; adjust intervals and thresholds, compare interface baselines, and schedule maintenance windows.
- **Native monitor alerts** - Notify on new unresolved monitor occurrences with persistent deduplication, a one-hour cooldown, and maintenance-window suppression.
- **MultiExec** - Review one exact command against explicitly selected connected SSH sessions, confirm modifying or high-risk batches, and select or copy raw stdout/stderr independently for every target.
- **Secure vault commands** - Compose beside the terminal and execute an explicit SSH command template containing `$(vault credential.username)` or `$(vault credential.password)` references without exposing resolved values to React or terminal input history.
- **Semantic output colors** - Optionally highlights IP/CIDR addresses, MAC addresses, interfaces, VLANs, timestamps, status words, and ping results without changing the remote byte stream or overriding native ANSI colors.

### Session organization

- **Saved sessions** - Store connection profiles with protocol, host, port, username, vendor, model, device type, description, and tags.
- **Persistent local library** - Sessions, folders, and groups are stored in SQLite and restored automatically when SessionDock starts.
- **Session groups** - Build flat reusable groups whose sessions can overlap, edit membership from a searchable list, and connect up to 25 group members together with confirmation for larger batches.
- **Session editing and deletion** - Update saved profiles or remove them with confirmation from the session list, sidebar trash icon, or sidebar context menu.
- **Credential profile editing** - Update vault-backed usernames and passwords, explicitly reveal the current password when needed, and repair profiles with missing secrets.
- **Session folder assignment** - Choose a folder while creating or editing a session, or drag sessions between folders and the permanent Unfiled area.
- **Nested folders** - Build multi-level folder hierarchies and drag folders into other folders.
- **Root reordering** - Drag nested folders back to the top level using the Sidebar root target.
- **Content-preserving folder deletion** - Delete a folder while moving its direct child folders and sessions to the deleted folder's parent.
- **Folder context actions** - Right-click a folder to create a session or nested folder inside it, rename it, export its subtree as JSON/CSV, or delete it.
- **Session search** - Search by name, host, vendor, model, description, and tags.
- **Command palette** - Press `Ctrl+K` to search sessions and run common application actions from the keyboard.
- **Native import and export** - Use Windows Open/Save dialogs for reliable JSON/CSV import and export to any user-selected path without credential secrets.
- **Export boundary** - Normal exports omit credential profiles, private-key paths, and jump-host routing links so restored data cannot silently inherit access paths.
- **Encrypted backups** - Create and restore password-encrypted AES-GCM backups from the Data settings page using native file dialogs.

### Interface and preferences

- **Dark, light, and system themes** - Choose a theme mode that persists across restarts, with high-contrast dark-mode text.
- **Accent colors** - Switch instantly between Blue, Cyan, Green, Purple, and Orange accents.
- **Configurable terminal behavior** - Apply terminal font family, font size, line height, cursor style and blink, scrollback, copy-on-select, visual bell, and semantic coloring to active terminals.
- **Home dashboard** - View connection summaries, favorites, recent sessions, and saved sessions.
- **Persistent workspace navigation** - Open Favorites, Recent, All Sessions, and folders without closing or obscuring connected terminal tabs.
- **Keyboard shortcuts** - Quickly create sessions, close tabs, change tabs, and open the command palette.
- **English and Hebrew UI** - Includes right-to-left layout support for Hebrew.
- **Local-first design** - No account, analytics, telemetry, or cloud backend; application data remains on the local device.
- **Native desktop experience** - Compact Tauri interface with custom SessionDock branding, no console window, and a Windows NSIS installer.
- **Signed automatic updates** - Check GitHub releases for signed updater manifests and install verified SessionDock updates in place.

## Using Transfers, Tunnels, and Diagnostics

These workspaces operate on an authenticated SSH connection. Transfers and tunnels use the active connected SSH pane when possible. Diagnostics asks for a connected SSH target. If none is available, SessionDock opens Quick Connect.

### Transfers

1. Open **Transfers** and select **Start transfer**.
2. Navigate local drives in the left pane and the connected device in the right pane.
3. Drag an individual file onto the other pane's background to use its current directory, or onto a directory row to target that folder. You can also select a file and use Upload/Download.
4. Keep **SFTP** selected for remote browsing and file management, or choose **SCP** for a single file at an absolute remote path.
5. Use the Transfers workspace to monitor progress, pause, resume, cancel, or retry.

### Tunnels

1. Open **Tunnels** and select **Create tunnel**.
2. Choose local forwarding, remote forwarding, or a dynamic SOCKS5 proxy and enter the listener and target details.
3. Start the tunnel. The Tunnels workspace shows its runtime endpoint and provides focus and stop controls.

All tunnel listeners are restricted to `127.0.0.1`.

### Diagnostics

1. Open **Diagnostics** and select **Run diagnostic**.
2. Choose a connected SSH device, or connect another device. Device Info opens only after that explicit selection.
3. Review, select, or copy bounded raw output in the Diagnostics workspace. History remains local across restarts until **Clear finished** is pressed.

Diagnostics use backend allowlisted commands; this workspace does not accept arbitrary commands.

### NetBox inventory

1. Open **Inventory**, add a source, and enter its HTTPS NetBox base URL and API token.
2. Select the source to browse up to 200 visible devices or search using NetBox's global device search.
3. Use **Connect** to open an unsaved SSH Quick Connect, or **Import** to create a local SSH session that still requires explicit authentication.

SessionDock calls only NetBox's device-list endpoint with `GET`; it does not create, update, or delete NetBox objects. The token remains in the edition-scoped operating-system vault and never enters SQLite, exports, or logs. Source name, base URL, verification time, and an opaque vault reference are stored locally. See [NetBox Integration](docs/NETBOX_INTEGRATION.md) for permissions, certificate expectations, and current limitations.

### Secure vault commands

1. Open a connected SSH terminal and select **Secure vault command** from its toolbar. Use the inline composer or open the full side panel.
2. Enter one command with references such as `$(vault hls3.username)` or `$(vault hls3.password)`. Quote profile names containing spaces or punctuation, for example `$(vault "Data Center".password)`.
3. Review the reference count. Commands containing a password require explicit acknowledgement that the expanded value may be visible in remote process arguments while the command runs.
4. Execute the command. Rust resolves exact credential-profile names from the OS vault, safely quotes values for the remote POSIX shell, runs a bounded SSH command channel, and emits only redacted command output and status metadata.

The template contains references only and may exist briefly in frontend state. Resolved usernames and passwords never return through IPC, enter the interactive terminal input stream, or get saved by SessionDock as command history. Expanded command and output buffers are zeroized after use. The remote operating system can still expose command-line arguments to sufficiently privileged users, shell auditing, or process inspection. Exact password echoes are redacted from displayed output on a best-effort basis; transformed, encoded, fragmented, or otherwise altered secret values may not be recognized. Do not use this workflow where remote command-line exposure is unacceptable.

### Network Health

1. Open **Network Health**, select a saved SSH session, and explicitly choose **Arista EOS** or **Cisco IOS / IOS-XE**.
2. Choose **Specific interface** and enter one interface, or choose **Entire device** and configure CPU and memory warning/critical thresholds. Select a 30-second-to-1-hour polling interval. Monitoring always uses provider-owned read-only commands; arbitrary command text is neither stored nor executed.
3. Review automatically refreshed health rollups, samples, matching logs, device resource trends, environment sensors, and incidents. **Run Now** durably queues a check without blocking the workspace, displays queued/running state, and reports the persisted outcome. Copy retained output, acknowledge or unacknowledge incidents, or compare interface samples with a baseline.
4. Add a maintenance window to suppress native notifications globally or for one session during planned work.

Arista EOS uses JSON `show` commands; Cisco IOS/IOS-XE uses conventional bounded text `show` commands. Device collection requests environment, CPU, memory, version, and uptime independently, preserving supported metrics when another command is unavailable. Unsupported metrics remain Unknown instead of being interpreted as failed hardware. Sanitized parser fixtures cover both providers; this release was not validated against physical Cisco hardware. Cisco NX-OS, Juniper Junos, and other platforms are not yet supported and are not treated as generic Cisco IOS devices.

The detached monitor worker starts with SessionDock, checks due work every second even while earlier checks are running, runs up to four different saved sessions concurrently, and prevents scheduled/manual overlap for the same session. Intervals are measured between run start times so SSH collection duration does not add scheduler drift. Manual requests remain queued through lease contention and are acknowledged only after a successful or failed sample is durably stored; a newer request cannot be consumed by an older run. A failed collection is retained as a failed sample without deleting prior history. The worker can continue after the main window exits, but it is not registered to start at OS login; monitoring therefore does not continue across a reboot until SessionDock is started again.

## Security

- Passwords stored exclusively in OS credential vaults (never in SQLite or config files)
- Private keys remain at their original filesystem path; optional passphrases are stored only in the OS credential vault
- SSH authentication handled entirely in-process (no external ssh.exe)
- SSH host keys are verified before authentication and rechecked by the backend before a terminal opens
- Every jump host is resolved, authenticated, and host-key verified independently; internal bridge listeners bind only to loopback
- SFTP reuses the authenticated SSH transport, validates remote paths and metadata, stages transfers before publishing, and requires confirmation before overwrite
- Closing an SSH pane cancels its active transfers; failed and cancelled jobs remove staged partial files where the remote server permits it
- Local tunnel listeners bind only to `127.0.0.1`, open one native SSH `direct-tcpip` channel per client, and stop with their owning pane
- Remote tunnel listeners request only server-side `127.0.0.1` binds, connect to an explicit local target, and are cancelled when their owning pane closes
- Dynamic SOCKS listeners bind only to `127.0.0.1`, support CONNECT without proxy authentication, and stop with their owning pane; SOCKS BIND and UDP are not supported
- Command snippets are bounded and validated before local SQLite storage; inserting a snippet never submits it, and destructive classification is user-authored metadata rather than a safety guarantee
- Device provider matching uses configured local metadata only; fallback never guesses a vendor, Quick Command classification is advisory, and commands are neither probed nor executed automatically
- Structured diagnostics accept provider and check identifiers only; Rust resolves a fixed allowlist, uses a separate SSH channel, caps runtime and combined output, cancels pane-owned jobs on close, and keeps global history in bounded memory only
- MultiExec reclassifies commands in Rust, treats classification as advisory, limits each batch to 25 unique connected panes, requires explicit acknowledgement for modifying commands and an exact target-count phrase for high-risk commands, and applies per-target runtime/output caps
- Secure vault commands accept only explicit `username` and `password` references, resolve exact profile names in Rust, require acknowledgement before password use, safely shell-quote resolved values, bound runtime/output, redact exact password echoes on a best-effort basis, and zeroize secret-bearing buffers after use
- Terminal logging is disabled by default, requires an explicit sensitive-data confirmation and native folder selection, writes create-new timestamped files locally, never uploads them, performs no claimed secret redaction, and flushes when its pane closes
- Auto reconnect remains disabled by default, never runs after an explicit disconnect, and stops for host-key trust decisions, interactive credential prompts, and authentication-stage failures
- No telemetry, no analytics, no cloud backend
- All data stays local on your device
- Credential vault abstraction for Windows Credential Manager and macOS Keychain
- NetBox access is HTTPS-only, redirect-free, GET-only, response-bounded, and backed by edition-isolated OS-vault tokens; imported sessions contain no NetBox credential
- BMC remote pages receive no SessionDock capability or privileged IPC access; popup creation is denied and navigation is limited to HTTP(S)
- Token-, ticket-, and session-bearing console URLs are available ephemerally but omitted from persistence and export
- Embedded BMC certificate validation remains enabled; SessionDock never applies a global TLS bypass
- VNC WebSockets bind only to `127.0.0.1`, require an unguessable path token and an approved SessionDock WebView origin, accept binary frames only, and close active bridge tasks with their owning proxy
- VNC protocol diagnostics retain only bounded handshake metadata; credentials, authentication payloads, and framebuffer traffic are never logged or persisted
- Embedded VNC never skips advertised encrypted RealVNC RA2 modes in favor of unencrypted RA2ne
- The main WebView applies a restrictive Content Security Policy that permits Tauri IPC/assets and explicitly scoped loopback development and VNC connections
- Monitor definitions contain provider and monitor identifiers rather than executable commands; interface names and resource thresholds are validated before persistence, provider output is bounded before local parsing, and transport failures remain separate from hardware incidents

### BMC limitations

- Vendor consoles that require Java applets, native browser extensions, or unrestricted popup windows may need External Browser mode.
- The "ignore TLS errors" preference applies only to the explicit connection diagnostic request. Tauri/WebView2 does not expose a safe per-child-WebView certificate bypass, so embedded consoles continue to validate certificates.
- Tab cookie isolation uses the platform WebView's incognito support. Behavior depends on the installed WebView2/WKWebView version.

### VNC security compatibility

The embedded viewer uses a pinned MPL-2.0 noVNC 1.7.0 fork. The Rust bridge transports RFB bytes unchanged; encryption is implemented and authenticated by the viewer protocol engine.

- RealVNC RA2 type 5 uses AES-128 and RA2_256 type 129 uses AES-256 with authenticated AES-EAX records for the full desktop session.
- SessionDock prefers RA2_256, requires explicit SHA-256 server-key approval, and rejects malformed records, authentication-tag failures, counter discontinuities, and encrypted-to-RA2ne downgrades.
- Embedded `SystemAuth + Encryption=AlwaysOn` interoperability passed against an authorized RealVNC test endpoint. Unknown proprietary security types remain unlabeled rather than guessed.
- VeNCrypt TLS/X.509 and other mechanisms outside the pinned viewer engine remain unsupported; the external RealVNC Viewer fallback does not change server settings or disable encryption.

## Tech Stack

| Component   | Technology                                                    |
| ----------- | ------------------------------------------------------------- |
| Framework   | Tauri 2                                                       |
| Frontend    | React 18 + TypeScript                                         |
| Build       | Vite 6                                                        |
| Styling     | Tailwind CSS 4                                                |
| Terminal    | xterm.js 5                                                    |
| SSH Backend | ssh2 crate (libssh2) - native in-process, no external ssh.exe |

| Database | SQLite with FTS5 (rusqlite) |
| Serial | serialport crate |
| Credentials | keyring crate (Win Credential Manager / macOS Keychain) |
| State | Zustand (with persist middleware) |
| i18n | react-i18next |
| Updates | tauri-plugin-updater |
| Icons | Lucide React + custom SessionDock application icons |

## Installation

### Windows

Download the Windows x64 NSIS installer from the [latest published GitHub release](https://github.com/nshitritIntel/SessionDock/releases/latest) and run it. The installer will:

- Install to Program Files
- Create a Start Menu shortcut
- Support clean uninstall via Add/Remove Programs
- Upgrade in-place over previous versions (no uninstall needed)

> **Note:** Since the app is unsigned, Windows SmartScreen may show a warning. Click "More info" -> "Run anyway".

## Development Setup

### Prerequisites

- [Node.js](https://nodejs.org/) 20
- [Rust](https://rustup.rs/) >= 1.89 (run `rustup default stable`)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++" workload
- [Tauri CLI](https://v2.tauri.app/start/prerequisites/) (installed via npm)

### Quick Start

```powershell
cd C:\projects\SessionDock

# Install frontend dependencies
npm ci

# Run isolated SessionDock Dev (hot-reload)
npm run tauri:dev

# Run frontend only (no Rust backend)
npm run dev
```

### Local Validation Build

```powershell
# Builds the application without creating or retaining an installer
.\build.ps1
```

> **Intel network users:** The build script automatically sets the proxy (`proxy-iil.intel.com:912`). If you're on a different network, remove the proxy lines from `build.ps1`.

### Release Builds

Development packages are generated manually by the **SessionDock Dev Build** workflow as short-lived Actions artifacts. They install as **SessionDock Dev**, use isolated data and credentials, and never enter the production update feed.

Production preparation and publication are separate owner-approved workflows. See [DEVELOPMENT.md](DEVELOPMENT.md), [RELEASE_PROCESS.md](RELEASE_PROCESS.md), and [ROLLBACK.md](ROLLBACK.md). Published Windows installers and signatures are retained in the committed `release/` archive through reviewed pull requests.

### Run Tests

```powershell
npm test          # unit tests
npm run lint      # TypeScript and React correctness lint
npx tsc --noEmit  # TypeScript check

# Dependency security audits
npm audit --audit-level=high
cargo install cargo-audit --version 0.22.2 --locked
cargo audit --manifest-path src-tauri/Cargo.toml
```

Dependency audits also run in CI when either lockfile changes and on a weekly schedule.

## Build Outputs

| Platform | Output                           | Location                                    |
| -------- | -------------------------------- | ------------------------------------------- |
| Windows  | Signed NSIS installer + updater  | GitHub Releases                             |
| Windows  | Local validation binary          | `src-tauri/target/release/sessiondock.exe`  |
| macOS    | Signed universal `.app` + `.dmg` | GitHub Releases after manual macOS workflow |

## Project Structure

```
SessionDock/
|-- public/                       # Browser favicon and in-app logo assets
|-- src/                          # React frontend
|   |-- components/               # UI components
|   |   |-- forms/                # Session, Folder, QuickConnect, Credential forms
|   |   |-- views/                # HomeView, SettingsView, SessionList
|   |   |-- terminal/             # TerminalView (xterm.js)
|   |   |-- tree/                 # FolderTree with drag-and-drop
|   |   |-- search/               # SearchPanel with highlighting
|   |   |-- Sidebar.tsx           # Navigation sidebar
|   |   |-- MainContent.tsx       # View routing and terminal display
|   |   |-- TerminalTabs.tsx      # Tab bar
|   |   |-- CommandPalette.tsx    # Ctrl+K command palette
|   |   |-- ToastContainer.tsx    # Toast notifications
|   |   `-- UpdateNotification.tsx # Auto-update UI
|   |-- stores/                   # Zustand state management
|   |   |-- appStore.ts           # UI state, tabs, navigation
|   |   |-- sessionStore.ts       # Sessions, folders, credentials
|   |   |-- settingsStore.ts      # Persistent settings
|   |   |-- themeStore.ts         # Theme mode + accent color
|   |   `-- toastStore.ts         # Notifications
|   |-- locales/                  # i18n (en.json, he.json)
|   |-- types/                    # TypeScript interfaces
|   |-- api/                      # Tauri IPC command wrappers
|   |-- utils/                    # Import/export, seed data
|   `-- hooks/                    # Keyboard shortcuts
|-- src-tauri/                    # Rust backend
|   |-- src/
|   |   |-- commands/             # Tauri IPC handlers
|   |   |   |-- sessions.rs       # Session CRUD + FTS5 search
|   |   |   |-- folders.rs        # Folder CRUD with nesting
|   |   |   |-- credentials.rs    # Credential profiles (vault integration)
|   |   |   |-- connections.rs    # SSH/Telnet connection management
|   |   |   |-- terminal.rs       # spawn/write/close terminal commands
|   |   |   |-- known_hosts.rs    # Host key verification
|   |   |   |-- data.rs           # Export JSON/CSV, import
|   |   |   `-- serial.rs         # Serial port listing
|   |   |-- terminal.rs           # Native SSH (ssh2/libssh2) + Telnet process manager
|   |   |-- credential_vault/     # OS vault abstraction (keyring)
|   |   |-- protocols/            # SSH, Telnet, Serial protocol types
|   |   |-- migrations/           # SQLite schema (FTS5, indexes)
|   |   |-- db.rs                 # Database init + migrations
|   |   |-- models.rs             # Data models (Session, Folder, etc.)
|   |   |-- error.rs              # Error types
|   |   `-- lib.rs                # Tauri app setup + command registration
|   |-- icons/                    # App icons (ICO, PNG, ICNS)
|   |-- capabilities/             # Tauri security permissions
|   |-- tauri.conf.json           # Stable Tauri configuration
|   `-- tauri.dev.conf.json       # Isolated Dev override
|-- scripts/                      # Build and update scripts
|-- .github/                      # CI/CD workflows
|   |-- workflows/ci.yml          # PR checks (lint, test, build)
|   |-- workflows/dev-build.yml   # Manual Dev Actions artifacts
|   |-- workflows/publish-dev-release.yml # Protected private Dev updater publication
|   |-- workflows/release.yml     # Owner-approved production draft preparation
|   |-- workflows/publish-release.yml # Separate production publication approval
|   `-- workflows/release-macos.yml # Owner-approved macOS artifact pipeline
|-- build.ps1                     # One-command build script
|-- DEVELOPMENT.md                # Stable/Dev development guide
|-- RELEASE_PROCESS.md            # Production approval and publication
|-- ROLLBACK.md                   # Binary and data recovery
|-- SECURITY.md                   # Security model documentation
|-- CONTRIBUTING.md               # Contribution guidelines
|-- CHANGELOG.md                  # Version history
`-- LICENSE                       # MIT
```

## Auto-Updates

Stable SessionDock includes a built-in signed update system:

1. On launch, it checks a GitHub Releases endpoint for new versions
2. If an update is available, a notification appears with version info and release notes
3. Click "Update Now" to download and install in-place (no manual uninstall needed)

SessionDock Dev never registers the production updater. Normal Dev builds support manual installation only; separately signed, updater-enabled Dev builds can use the authenticated private distribution channel after its end-to-end acceptance gate passes. Stable release preparation creates a signed draft after owner and environment approval; a separate owner-approved workflow verifies and publishes that draft. See [RELEASE_PROCESS.md](RELEASE_PROCESS.md) and [docs/PRIVATE_DEV_DISTRIBUTION.md](docs/PRIVATE_DEV_DISTRIBUTION.md).

Installed Stable copies check shortly after launch, whenever the app becomes active, and every six hours. The updater downloads, verifies, installs, and restarts SessionDock in place.

Do not publish a macOS artifact until the ARM64 runner, signing, notarization, installation, notification delivery, VNC interoperability, and worker lifecycle have been validated on a physical or representative Apple Silicon system.

Keep `src-tauri/.tauri-private-key` and `src-tauri/.tauri-key-password` private and backed up securely. Losing either prevents existing installations from trusting future updates. Never commit them to Git.

## Keyboard Shortcuts

| Shortcut         | Action               |
| ---------------- | -------------------- |
| `Ctrl+K`         | Open command palette |
| `Ctrl+N`         | New session          |
| `Ctrl+W`         | Close current tab    |
| `Ctrl+Tab`       | Next tab             |
| `Ctrl+Shift+Tab` | Previous tab         |

## License

MIT License - see [LICENSE](LICENSE)

## Security Policy

See [SECURITY.md](SECURITY.md) for vulnerability reporting.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines.
