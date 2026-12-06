# NetBox Integration

SessionDock's NetBox integration is a read-only inventory browser. It discovers device metadata for Quick Connect and local session creation without changing NetBox.

## Configure a source

1. In NetBox, create a dedicated user or service identity for SessionDock.
2. Grant only the object permissions needed to view the devices and related metadata that the identity should expose. Do not grant add, change, or delete permissions.
3. Create an API token for that identity.
4. In SessionDock, open **Inventory**, select **Add source**, and enter a name, the HTTPS NetBox base URL, and the token. Stable and Dev sources are configured separately.
5. Use **Test** to verify connectivity and token visibility before browsing devices.

Use the base URL at which NetBox is hosted, including any deployment subpath. SessionDock rejects HTTP URLs, embedded credentials, query strings, and fragments. Redirects are not followed, so configure the final canonical HTTPS URL. The server certificate must validate normally; SessionDock provides no TLS bypass.

Enter the raw token value when possible. SessionDock also accepts and strips the full `Bearer nbt_<key>.<token>` or `Token <token>` value shown by NetBox after creation. It uses NetBox's `Token` scheme for legacy v1 tokens and the `Bearer` scheme for v2 tokens whose value starts with `nbt_`.

## Troubleshoot forbidden responses

SessionDock checks the reason returned by the original device-list request. It does not send a second authentication probe or display raw response text:

- If NetBox authenticates the token but denies device access, grant the token's user or group an Object Permission with the **View** action for **DCIM > Device** (`dcim.view_device`). Ensure any permission constraints include the devices SessionDock should browse.
- If NetBox rejects the token, verify that it is enabled, has not expired, and either has an empty **Allowed IPs** field or permits the client IP address NetBox sees through its proxy configuration.

Do not grant add, change, or delete permissions. A write-disabled token is sufficient for SessionDock.

If the reason is unrecognized, a proxy or gateway may have returned the denial. Ask the administrator whether the device-list GET reached NetBox at the time of the test before replacing credentials. The Windows Dev updater's GitHub proxy does not override Inventory's proxy settings.

## Security boundary

The React UI holds a newly entered token only while the source form is open and sends it through a narrow Tauri command. Rust validates the token and stores it in the edition-scoped operating-system credential vault. SQLite stores only non-secret source metadata and an opaque vault reference.

SessionDock:

- sends the token only in a sensitive `Authorization` header;
- performs only `GET` requests to `api/dcim/devices/`;
- disables redirects;
- uses connection and request timeouts;
- rejects responses larger than 5 MiB;
- does not include tokens or response bodies in user-visible errors;
- removes the vault token when its source is deleted;
- excludes NetBox tokens and source credentials from normal exports.

Stable and Dev use separate credential-vault namespaces. Configure disposable Development credentials in SessionDock Dev rather than copying Stable application data.

## Device actions

Discovered devices do not appear in the sidebar's **Unfiled** section. Use **Import** only when you want a saved session to organize in folders.

Stable and Dev load the first page of each configured source at startup. Inventory searches add further results to a local device catalog. Cached targets are identified by source and NetBox device ID, not by address. Device Notes do not require an import. Diagnostics, transfers, and tunnels require a live authenticated SSH connection. For unattended Network Health monitoring, import a saved SSH profile and configure non-interactive authentication. Devices without a primary IP can have notes but cannot connect.

Inventory shows the priority of open notes: low (gray), normal (blue), high (red), and critical (purple). Recent records opened saved and Inventory sessions, including after a restart. Ordinary session exports omit unimported Inventory targets and their notes. Removing a source removes its cached devices, notes, and history, but not explicitly imported profiles. Add a new source to change NetBox instances.

**Connect** opens SSH Quick Connect with the device's normalized primary address, port 22, and no saved session or credential.

**Import** creates a local SSH session with manual authentication. It copies normalized, non-secret metadata such as name, address, vendor, model, device type, site/rack description, and tags. It does not write to NetBox or import the NetBox API token into the session.

## Current limitations

- NetBox is the only inventory provider currently available.
- Each browse or search request returns at most 200 devices. Additional pagination is not yet available.
- Device discovery uses NetBox's global `q` search parameter and the fixed device-list endpoint.
- Primary IP prefix lengths are removed before Quick Connect or import.
- NetBox custom fields are intentionally not exposed.
- Imported sessions default to SSH on port 22 and manual authentication; adjust the local session afterward when required.
- Cached metadata reflects the last successful fetch; it is not a live membership or reachability check. There is no periodic polling, webhook, or writeback.
