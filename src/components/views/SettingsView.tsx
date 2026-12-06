import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useThemeStore, ThemeMode, AccentColor } from "../../stores/themeStore";
import { useSettingsStore } from "../../stores/settingsStore";
import { useAppVersion } from "../../hooks/useAppVersion";
import { useBuildInfo } from "../../hooks/useBuildInfo";
import { useSessionStore } from "../../stores/sessionStore";
import { useToastStore } from "../../stores/toastStore";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import {
  clearRecentSessions,
  createDeviceNote,
  createFolder,
  createSession,
  getDeviceNotes,
  getFolders,
  getSessions,
  resetApplicationData,
  updateDeviceNote,
} from "../../api/commands";
import {
  createCsvExport,
  createSafeExport,
  importFolderHierarchy,
  openTextFile,
  parseCsvImportData,
  parseJsonImport,
  saveTextFile,
  type SafeExportData,
  type SafeExportSession,
} from "../../utils/importExport";
import { decryptBackup, encryptBackup } from "../../utils/encryptedBackup";
import { safePersistedBmcUrl } from "../../utils/bmcUrl";
import { nativeInvoke } from "../../api/native";
import { formatBuildInfo } from "../../utils/buildInfo";
import { DevUpdaterSettings } from "../settings/DevUpdaterSettings";
import type { CreateSessionRequest, Session } from "../../types";
import { appDisplayName, isDevEdition } from "../../config/edition";
import {
  Settings as SettingsIcon,
  Monitor,
  Palette,
  Terminal,
  Shield,
  Database,
  Info,
  Globe,
  Trash2,
  Copy,
} from "lucide-react";

interface KnownHost {
  id: string;
  host: string;
  port: number;
  key_type: string;
  fingerprint: string;
}

type SettingsTab =
  "general" | "appearance" | "terminal" | "ssh" | "security" | "data" | "about";

export function SettingsView() {
  const { t } = useTranslation();
  const [activeTab, setActiveTab] = useState<SettingsTab>("general");

  const tabs: { id: SettingsTab; icon: typeof Monitor; label: string }[] = [
    { id: "general", icon: SettingsIcon, label: t("settings.general") },
    { id: "appearance", icon: Palette, label: t("settings.appearance") },
    { id: "terminal", icon: Terminal, label: t("settings.terminal") },
    { id: "ssh", icon: Globe, label: t("settings.ssh") },
    { id: "security", icon: Shield, label: t("settings.security") },
    { id: "data", icon: Database, label: t("settings.data") },
    { id: "about", icon: Info, label: t("settings.about") },
  ];

  return (
    <div className="flex h-full">
      {/* Settings nav */}
      <div className="w-48 border-r border-dock-border py-4 space-y-0.5">
        {tabs.map(({ id, icon: Icon, label }) => (
          <button
            key={id}
            onClick={() => setActiveTab(id)}
            className={`w-full flex items-center gap-2 px-4 py-2 text-xs transition-colors ${
              activeTab === id
                ? "bg-dock-accent/15 text-dock-accent border-r-2 border-dock-accent"
                : "text-dock-text-muted hover:text-dock-text hover:bg-dock-surface"
            }`}
          >
            <Icon size={14} />
            <span>{label}</span>
          </button>
        ))}
      </div>

      {/* Settings content */}
      <div className="flex-1 overflow-y-auto p-6">
        <h2 className="text-lg font-semibold text-dock-text mb-6">
          {tabs.find((t) => t.id === activeTab)?.label}
        </h2>

        {activeTab === "general" && <GeneralSettings />}
        {activeTab === "appearance" && <AppearanceSettings />}
        {activeTab === "terminal" && <TerminalSettings />}
        {activeTab === "ssh" && <SshSettings />}
        {activeTab === "about" && <AboutSettings />}
        {activeTab === "security" && <SecuritySettings />}
        {activeTab === "data" && <DataSettings />}
      </div>
    </div>
  );
}

function GeneralSettings() {
  const { t } = useTranslation();
  const s = useSettingsStore();
  const credentials = useSessionStore((state) => state.credentials);
  const passwordCredentials = credentials.filter(
    (credential) => credential.authentication_method === "password",
  );
  const selectedCredentialProfileId = passwordCredentials.some(
    (credential) => credential.id === s.defaultQuickConnectCredentialProfileId,
  ) ? s.defaultQuickConnectCredentialProfileId : "";
  return (
    <div className="space-y-6 max-w-lg">
      <SettingGroup title="Startup">
        <LiveToggle
          label="Confirm before closing active sessions"
          checked={s.confirmCloseActive}
          onChange={(v) => s.updateSetting("confirmCloseActive", v)}
        />
        <LiveToggle
          label="Start minimized"
          checked={s.startMinimized}
          onChange={(v) => s.updateSetting("startMinimized", v)}
        />
      </SettingGroup>
      <SettingGroup title="Defaults">
        <LiveSelect
          label="Default protocol"
          options={["SSH", "Telnet", "Serial"]}
          value={s.defaultProtocol}
          onChange={(v) => s.updateSetting("defaultProtocol", v)}
        />
        <LiveInput
          label="Default SSH port"
          value={String(s.defaultSshPort)}
          type="number"
          onChange={(v) => s.updateSetting("defaultSshPort", parseInt(v) || 22)}
        />
        <LiveInput
          label="Default Telnet port"
          value={String(s.defaultTelnetPort)}
          type="number"
          onChange={(v) =>
            s.updateSetting("defaultTelnetPort", parseInt(v) || 23)
          }
        />
        <LiveInput
          label={t("quickConnect.defaultUsername")}
          value={s.defaultQuickConnectUsername}
          onChange={(v) => s.updateSetting("defaultQuickConnectUsername", v)}
        />
        <div className="flex items-center justify-between gap-3">
          <label htmlFor="default-quick-connect-credential" className="text-xs text-dock-text-muted">
            {t("quickConnect.defaultCredentialProfile")}
          </label>
          <select
            id="default-quick-connect-credential"
            value={selectedCredentialProfileId}
            onChange={(event) => s.updateSetting("defaultQuickConnectCredentialProfileId", event.target.value)}
            className="max-w-64 px-2 py-1 rounded bg-dock-bg border border-dock-border text-xs text-dock-text focus:border-dock-accent focus:outline-none"
          >
            <option value="">{t("quickConnect.noDefaultCredential")}</option>
            {passwordCredentials.map((credential) => (
              <option key={credential.id} value={credential.id}>{credential.name} ({credential.username})</option>
            ))}
          </select>
        </div>
      </SettingGroup>
      <SettingGroup title="Language">
        <LiveSelect
          label="Language"
          options={["English", "עברית"]}
          value={s.language}
          onChange={(v) => s.updateSetting("language", v)}
        />
      </SettingGroup>
    </div>
  );
}

function AppearanceSettings() {
  const { mode, setMode, accent, setAccent } = useThemeStore();
  const s = useSettingsStore();

  return (
    <div className="space-y-6 max-w-lg">
      <SettingGroup title="Theme">
        <div className="flex items-center justify-between">
          <span className="text-xs text-dock-text-muted">Mode</span>
          <div className="flex gap-1">
            {(["dark", "light", "system"] as ThemeMode[]).map((m) => (
              <button
                key={m}
                onClick={() => setMode(m)}
                className={`px-3 py-1.5 rounded text-xs capitalize transition-colors ${
                  mode === m
                    ? "bg-dock-accent text-white"
                    : "bg-dock-surface text-dock-text-muted hover:text-dock-text"
                }`}
              >
                {m}
              </button>
            ))}
          </div>
        </div>
        <div className="flex items-center justify-between">
          <span className="text-xs text-dock-text-muted">Accent color</span>
          <div className="flex gap-1">
            {(
              ["Blue", "Cyan", "Green", "Purple", "Orange"] as AccentColor[]
            ).map((c) => (
              <button
                key={c}
                onClick={() => setAccent(c)}
                className={`w-6 h-6 rounded-full border-2 transition-all ${
                  accent === c
                    ? "border-dock-text scale-110"
                    : "border-transparent"
                }`}
                style={{
                  backgroundColor:
                    c === "Blue"
                      ? "#5b8af5"
                      : c === "Cyan"
                        ? "#7dcfff"
                        : c === "Green"
                          ? "#73daca"
                          : c === "Purple"
                            ? "#bb9af7"
                            : "#ff9e64",
                }}
                title={c}
              />
            ))}
          </div>
        </div>
      </SettingGroup>
      <SettingGroup title="Layout">
        <LiveToggle
          label="Animations"
          checked={s.animations}
          onChange={(v) => s.updateSetting("animations", v)}
        />
        <LiveToggle
          label="Reduced motion"
          checked={s.reducedMotion}
          onChange={(v) => s.updateSetting("reducedMotion", v)}
        />
      </SettingGroup>
    </div>
  );
}

function TerminalSettings() {
  const s = useSettingsStore();
  return (
    <div className="space-y-6 max-w-lg">
      <SettingGroup title="Font">
        <LiveInput
          label="Font family"
          value={s.fontFamily}
          onChange={(v) => s.updateSetting("fontFamily", v)}
        />
        <LiveInput
          label="Font size"
          value={String(s.fontSize)}
          type="number"
          onChange={(v) => s.updateSetting("fontSize", parseInt(v) || 14)}
        />
        <LiveInput
          label="Line height"
          value={String(s.lineHeight)}
          type="number"
          onChange={(v) => s.updateSetting("lineHeight", parseFloat(v) || 1.2)}
        />
      </SettingGroup>
      <SettingGroup title="Cursor">
        <LiveSelect
          label="Cursor style"
          options={["Block", "Underline", "Bar"]}
          value={s.cursorStyle}
          onChange={(v) => s.updateSetting("cursorStyle", v)}
        />
        <LiveToggle
          label="Cursor blink"
          checked={s.cursorBlink}
          onChange={(v) => s.updateSetting("cursorBlink", v)}
        />
      </SettingGroup>
      <SettingGroup title="Behavior">
        <LiveInput
          label="Scrollback lines"
          value={String(s.scrollbackLines)}
          type="number"
          onChange={(v) =>
            s.updateSetting("scrollbackLines", parseInt(v) || 10000)
          }
        />
        <LiveToggle
          label="Copy on select"
          checked={s.copyOnSelect}
          onChange={(v) => s.updateSetting("copyOnSelect", v)}
        />
        <LiveSelect
          label="Bell"
          options={["None", "Visual"]}
          value={s.bellMode === "Visual" ? "Visual" : "None"}
          onChange={(v) => s.updateSetting("bellMode", v)}
        />
        <LiveToggle
          label="Semantic output colors"
          checked={s.semanticTerminalColors}
          onChange={(v) => s.updateSetting("semanticTerminalColors", v)}
        />
      </SettingGroup>
    </div>
  );
}

function SecuritySettings() {
  return (
    <div className="space-y-6 max-w-lg">
      <SettingGroup title="Credential Vault">
        <div className="px-3 py-2 rounded bg-dock-success/10 border border-dock-success/20 text-xs text-dock-success">
          ✓ OS credential vault available (Windows Credential Manager)
        </div>
      </SettingGroup>
      {isDevEdition && <DevUpdaterSettings />}
    </div>
  );
}

function AboutSettings() {
  const { version: packageVersion, loading: packageVersionLoading } =
    useAppVersion();
  const { buildInfo, loading: buildInfoLoading } = useBuildInfo();
  const addToast = useToastStore((state) => state.addToast);
  const version = buildInfo?.version ?? packageVersion;
  const loading = packageVersionLoading || buildInfoLoading;

  const copyBuildInfo = async () => {
    if (!buildInfo) return;
    try {
      await writeText(formatBuildInfo(buildInfo));
      addToast("success", "Build information copied");
    } catch (error) {
      addToast("error", `Could not copy build information: ${String(error)}`);
    }
  };

  return (
    <div className="space-y-4 max-w-lg">
      <div className="flex items-center gap-3 mb-6">
        <img
          src="/icon-48.png"
          alt=""
          aria-hidden="true"
          width="48"
          height="48"
          className="w-12 h-12"
        />
        <div>
          <h3 className="text-sm font-semibold text-dock-text">
            {appDisplayName}
          </h3>
          <p className="text-xs text-dock-text-muted">
            {loading ? "Loading version..." : `Version ${version || "Unknown"}`}
          </p>
        </div>
      </div>
      <div className="space-y-2 text-xs text-dock-text-muted">
        <p>
          Edition:{" "}
          {buildInfo?.edition ?? (isDevEdition ? "Development" : "Stable")}
        </p>
        <p>
          Commit:{" "}
          <span className="font-mono break-all">
            {buildInfo?.commit_sha ?? "Unknown"}
          </span>
        </p>
        <p>
          Branch:{" "}
          <span className="font-mono">{buildInfo?.branch ?? "Unknown"}</span>
        </p>
        <p>Build date: {buildInfo?.build_date ?? "Unknown"}</p>
        <p>Build number: {buildInfo?.build_number ?? "Unknown"}</p>
        <p>
          Update channel:{" "}
          {buildInfo?.update_channel ??
            (isDevEdition ? "development-manual" : "stable")}
        </p>
        <p>
          Platform:{" "}
          {buildInfo
            ? `${buildInfo.operating_system} ${buildInfo.architecture}`
            : "Unknown"}
        </p>
        <p>License: MIT</p>
        <p>No telemetry • No analytics • No cloud</p>
      </div>
      <div className="flex items-center gap-3 pt-4 border-t border-dock-border">
        <button
          type="button"
          onClick={() => void copyBuildInfo()}
          disabled={!buildInfo}
          className="inline-flex items-center gap-1.5 text-xs text-dock-accent hover:text-dock-accent-hover disabled:cursor-not-allowed disabled:text-dock-text-muted"
        >
          <Copy size={13} />
          Copy Build Information
        </button>
        <button
          onClick={() => {
            import("@tauri-apps/plugin-shell").then((m) =>
              m.open("https://github.com/nshitritIntel/SessionDock"),
            );
          }}
          className="text-xs text-dock-accent hover:text-dock-accent-hover"
        >
          GitHub Repository →
        </button>
      </div>
    </div>
  );
}

// --- Reusable setting components ---

function SshSettings() {
  const s = useSettingsStore();
  return (
    <div className="space-y-6 max-w-lg">
      <SettingGroup title="Connection">
        <LiveInput
          label="Keepalive interval (seconds)"
          value={String(s.sshKeepalive)}
          type="number"
          onChange={(v) => s.updateSetting("sshKeepalive", parseInt(v) || 60)}
        />
      </SettingGroup>
      <SettingGroup title="Host Key Verification">
        <div className="rounded border border-dock-border bg-dock-surface/40 p-3">
          <p className="text-xs font-medium text-dock-text">
            Strict verification enabled
          </p>
          <p className="mt-1 text-[11px] leading-5 text-dock-text-muted">
            New SSH host keys require explicit trust. Changed keys always block
            the connection until the saved trust entry is reviewed and removed.
          </p>
        </div>
        <KnownHosts />
      </SettingGroup>
    </div>
  );
}

function KnownHosts() {
  const [hosts, setHosts] = useState<KnownHost[]>([]);
  const [loading, setLoading] = useState(true);
  const addToast = useToastStore((state) => state.addToast);

  const loadHosts = useCallback(async () => {
    try {
      setHosts(await nativeInvoke<KnownHost[]>("get_known_hosts"));
    } catch (error) {
      addToast("error", `Could not load trusted hosts: ${error}`);
    } finally {
      setLoading(false);
    }
  }, [addToast]);

  useEffect(() => {
    void loadHosts();
  }, [loadHosts]);

  const removeHost = async (host: KnownHost) => {
    if (
      !window.confirm(
        `Remove trust for ${host.host}:${host.port}?\n\nThe next connection will require you to verify its fingerprint again.`,
      )
    )
      return;
    try {
      await nativeInvoke("remove_known_host", { id: host.id });
      setHosts((current) => current.filter((item) => item.id !== host.id));
      addToast("success", `Removed trusted host ${host.host}:${host.port}`);
    } catch (error) {
      addToast("error", `Could not remove trusted host: ${error}`);
    }
  };

  if (loading)
    return (
      <p className="text-[11px] text-dock-text-muted">
        Loading trusted hosts...
      </p>
    );
  if (hosts.length === 0)
    return (
      <p className="text-[11px] text-dock-text-muted">No trusted SSH hosts.</p>
    );

  return (
    <div className="divide-y divide-dock-border overflow-hidden rounded border border-dock-border">
      {hosts.map((host) => (
        <div key={host.id} className="flex items-start gap-3 p-3">
          <div className="min-w-0 flex-1" dir="ltr">
            <p className="truncate text-xs font-medium text-dock-text">
              {host.host}:{host.port}
            </p>
            <p className="mt-1 truncate font-mono text-[10px] text-dock-text-muted">
              {host.key_type} {host.fingerprint}
            </p>
          </div>
          <button
            type="button"
            onClick={() => void removeHost(host)}
            className="shrink-0 rounded p-1.5 text-dock-text-muted hover:bg-red-500/10 hover:text-red-400"
            title="Remove trusted host"
            aria-label={`Remove trusted host ${host.host}:${host.port}`}
          >
            <Trash2 size={14} />
          </button>
        </div>
      ))}
    </div>
  );
}

function DataSettings() {
  const {
    sessions,
    folders,
    setSessions,
    setFolders,
    setGroups,
    setCredentials,
  } = useSessionStore();
  const addToast = useToastStore((state) => state.addToast);
  const [busyAction, setBusyAction] = useState<string | null>(null);

  const safeExport = async () => createSafeExport(sessions, folders, new Map(), await getDeviceNotes());
  const dateStamp = new Date().toISOString().slice(0, 10);

  const runAction = async (name: string, action: () => Promise<void>) => {
    setBusyAction(name);
    try {
      await action();
    } catch (error) {
      addToast(
        "error",
        `${name} failed: ${error instanceof Error ? error.message : String(error)}`,
      );
    } finally {
      setBusyAction(null);
    }
  };

  const refreshData = async () => {
    const [savedSessions, savedFolders] = await Promise.all([
      getSessions(),
      getFolders(),
    ]);
    setSessions(savedSessions);
    setFolders(savedFolders);
  };

  const importData = async (data: SafeExportData) => {
    const folderIds = await importFolderHierarchy(data.folders, createFolder);
    const sessionIds = new Map<string, string>();
    let imported = 0;
    for (const session of data.sessions) {
      const created = await createSession(toCreateSessionRequest(session, folderIds));
      if (session.source_ref) sessionIds.set(session.source_ref, created.id);
      imported++;
    }
    let importedNotes = 0;
    for (const note of data.device_notes ?? []) {
      const sessionId = sessionIds.get(note.session_ref);
      if (!sessionId) continue;
      const created = await createDeviceNote({
        sessionId,
        content: note.content,
        priority: note.priority,
        dueDate: note.due_date,
      });
      if (note.completed || note.pinned) {
        await updateDeviceNote({ id: created.id, completed: note.completed, pinned: note.pinned });
      }
      importedNotes++;
    }
    await refreshData();
    addToast(
      "success",
      `Imported ${imported} sessions, ${folderIds.size} folders, and ${importedNotes} notes`,
    );
  };

  const importJsonContent = async (content: string) => {
    const data = parseJsonImport(content);
    if (!data)
      throw new Error("The selected file is not a valid SessionDock export");
    await importData(data);
  };

  const importCsvContent = async (content: string) => {
    const parsed = parseCsvImportData(content);
    if (parsed.sessions.length === 0)
      throw new Error("The CSV file does not contain any sessions");
    const folderIds = await importFolderHierarchy(parsed.folders, createFolder);
    for (const session of parsed.sessions)
      await createSession(toCreateSessionRequest(session, folderIds));
    await refreshData();
    addToast(
      "success",
      `Imported ${parsed.sessions.length} sessions and ${folderIds.size} folders`,
    );
  };

  const actionButton = (
    name: string,
    label: string,
    action: () => Promise<void>,
    danger = false,
  ) => (
    <button
      onClick={() => void runAction(name, action)}
      disabled={busyAction !== null}
      className={`w-full px-3 py-2 rounded text-xs transition-colors text-left disabled:opacity-50 ${
        danger
          ? "bg-dock-error/10 text-dock-error border border-dock-error/20 hover:bg-dock-error/20"
          : "bg-dock-surface text-dock-text-muted hover:text-dock-text hover:bg-dock-border"
      }`}
    >
      {busyAction === name ? `${label}...` : label}
    </button>
  );

  return (
    <div className="space-y-6 max-w-lg">
      <SettingGroup title="Database">
        <div className="flex items-center justify-between">
          <span className="text-xs text-dock-text-muted">Location</span>
          <span className="text-xs text-dock-text font-mono truncate max-w-[280px]">
            %APPDATA%\
            {isDevEdition ? "com.sessiondock.app.dev" : "com.sessiondock.app"}
            \sessiondock.db
          </span>
        </div>
      </SettingGroup>
      <SettingGroup title="Export">
        <div className="space-y-2">
          {actionButton(
            "Export JSON",
            "Export all sessions (JSON)",
            async () => {
              const path = await saveTextFile(
                JSON.stringify(await safeExport(), null, 2),
                `sessiondock-${dateStamp}.json`,
                "JSON",
                ["json"],
              );
              if (path) addToast("success", `JSON export saved to ${path}`);
            },
          )}
          {actionButton("Export CSV", "Export all sessions (CSV)", async () => {
            const path = await saveTextFile(
              createCsvExport(sessions, folders),
              `sessiondock-${dateStamp}.csv`,
              "CSV",
              ["csv"],
            );
            if (path) addToast("success", `CSV export saved to ${path}`);
          })}
          {actionButton(
            "Encrypted backup",
            "Create encrypted backup",
            async () => {
              const password = window.prompt(
                "Enter a password for this backup:",
              );
              if (!password) return;
              const confirmation = window.prompt(
                "Confirm the backup password:",
              );
              if (password !== confirmation)
                throw new Error("The passwords do not match");
              const encrypted = await encryptBackup(
                JSON.stringify(await safeExport()),
                password,
              );
              const path = await saveTextFile(
                encrypted,
                `sessiondock-${dateStamp}.sessiondock-backup`,
                "SessionDock Backup",
                ["sessiondock-backup"],
              );
              if (path)
                addToast("success", `Encrypted backup saved to ${path}`);
            },
          )}
        </div>
      </SettingGroup>
      <SettingGroup title="Import">
        <div className="space-y-2">
          {actionButton("Import JSON", "Import from JSON file", async () => {
            const file = await openTextFile("JSON", ["json"]);
            if (file) await importJsonContent(file.content);
          })}
          {actionButton("Import CSV", "Import from CSV file", async () => {
            const file = await openTextFile("CSV", ["csv"]);
            if (file) await importCsvContent(file.content);
          })}
          {actionButton(
            "Restore backup",
            "Restore encrypted backup",
            async () => {
              const file = await openTextFile("SessionDock Backup", [
                "sessiondock-backup",
              ]);
              if (!file) return;
              const password = window.prompt("Enter the backup password:");
              if (!password) return;
              await importJsonContent(
                await decryptBackup(file.content, password),
              );
            },
          )}
        </div>
      </SettingGroup>
      <SettingGroup title="Danger Zone">
        <div className="space-y-2">
          {actionButton(
            "Clear recent sessions",
            "Clear recent sessions",
            async () => {
              await clearRecentSessions();
              setSessions(
                sessions.map((session) => ({
                  ...session,
                  last_connected_at: undefined,
                  connection_count: 0,
                })),
              );
              addToast("success", "Recent session history cleared");
            },
            true,
          )}
          {actionButton(
            "Reset application data",
            "Reset all application data",
            async () => {
              if (
                !window.confirm(
                  "Delete all sessions, folders, credentials, snippets, and local application data? This cannot be undone.",
                )
              )
                return;
              await resetApplicationData();
              setSessions([]);
              setFolders([]);
              setGroups([]);
              setCredentials([]);
              localStorage.clear();
              window.location.reload();
            },
            true,
          )}
        </div>
      </SettingGroup>
    </div>
  );
}

function toCreateSessionRequest(
  session: SafeExportSession | Partial<Session>,
  folderIds = new Map<string, string>(),
): CreateSessionRequest {
  const protocol =
    session.protocol === "telnet" ||
    session.protocol === "serial" ||
    session.protocol === "bmc" ||
    session.protocol === "vnc"
      ? session.protocol
      : "ssh";
  const authenticationMethod =
    session.authentication_method === "private_key" ||
    session.authentication_method === "ssh_agent" ||
    session.authentication_method === "manual"
      ? session.authentication_method
      : "password";

  return {
    name: session.name?.trim() || "Imported session",
    host: session.host || "",
    port:
      session.port ??
      (protocol === "ssh"
        ? 22
        : protocol === "telnet"
          ? 23
          : protocol === "bmc"
            ? 443
            : protocol === "vnc"
              ? 5900
              : 0),
    protocol,
    username: session.username,
    authentication_method: authenticationMethod,
    folder_id: session.folder_id ? folderIds.get(session.folder_id) : undefined,
    device_type: session.device_type,
    vendor: session.vendor,
    model: session.model,
    description: session.description,
    notes: session.notes,
    favorite: session.favorite ?? false,
    startup_command: session.startup_command,
    connection_timeout: session.connection_timeout ?? 30,
    keepalive_interval: session.keepalive_interval ?? 60,
    reconnect_mode:
      session.reconnect_mode === "once" ||
      session.reconnect_mode === "automatic"
        ? session.reconnect_mode
        : "disabled",
    tags: "tags" in session ? session.tags : undefined,
    bmc_use_https: session.bmc_use_https,
    bmc_web_path: session.bmc_web_path,
    bmc_console_url: safePersistedBmcUrl(session.bmc_console_url),
    bmc_viewer_mode: session.bmc_viewer_mode,
    bmc_open_console_automatically: session.bmc_open_console_automatically,
    bmc_open_fullscreen: session.bmc_open_fullscreen,
    bmc_timeout_seconds: session.bmc_timeout_seconds,
    bmc_server_hostname: session.bmc_server_hostname,
    bmc_server_serial_number: session.bmc_server_serial_number,
    bmc_rack: session.bmc_rack,
    bmc_rack_unit: session.bmc_rack_unit,
    bmc_site: session.bmc_site,
    bmc_redfish_enabled: session.bmc_redfish_enabled,
    bmc_cookie_persistence: session.bmc_cookie_persistence,
  };
}

function SettingGroup({
  title,
  children,
}: {
  title: string;
  children: React.ReactNode;
}) {
  return (
    <div>
      <h3 className="text-xs font-medium text-dock-text mb-3">{title}</h3>
      <div className="space-y-3">{children}</div>
    </div>
  );
}

function LiveToggle({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <label className="flex items-center justify-between cursor-pointer">
      <span className="text-xs text-dock-text-muted">{label}</span>
      <button
        onClick={() => onChange(!checked)}
        className={`w-8 h-4 rounded-full transition-colors ${checked ? "bg-dock-accent" : "bg-dock-border"}`}
      >
        <div
          className={`w-3 h-3 rounded-full bg-white transition-transform ${checked ? "translate-x-4.5" : "translate-x-0.5"}`}
        />
      </button>
    </label>
  );
}

function LiveSelect({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: string[];
  value: string;
  onChange: (v: string) => void;
}) {
  return (
    <div className="flex items-center justify-between">
      <span className="text-xs text-dock-text-muted">{label}</span>
      <select
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="px-2 py-1 rounded bg-dock-bg border border-dock-border text-xs text-dock-text focus:border-dock-accent focus:outline-none"
      >
        {options.map((opt) => (
          <option key={opt} value={opt}>
            {opt}
          </option>
        ))}
      </select>
    </div>
  );
}

function LiveInput({
  label,
  value,
  type = "text",
  onChange,
}: {
  label: string;
  value: string;
  type?: string;
  onChange: (v: string) => void;
}) {
  return (
    <div className="flex items-center justify-between">
      <span className="text-xs text-dock-text-muted">{label}</span>
      <input
        type={type}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="w-48 px-2 py-1 rounded bg-dock-bg border border-dock-border text-xs text-dock-text focus:border-dock-accent focus:outline-none"
      />
    </div>
  );
}
