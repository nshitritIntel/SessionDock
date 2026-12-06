import { useState } from "react";
import { useTranslation } from "react-i18next";
import { X, AlertTriangle } from "lucide-react";
import type { BmcSessionConfig, Protocol } from "../../types";
import { BmcSessionFields } from "./BmcSessionFields";
import { SerialConnectionFields } from "./SerialConnectionFields";
import { useSessionStore } from "../../stores/sessionStore";
import { useSettingsStore } from "../../stores/settingsStore";

interface QuickConnectProps {
  onConnect: (config: QuickConnectConfig) => void;
  onCancel: () => void;
  initialConfig?: Partial<QuickConnectConfig>;
}

export interface QuickConnectConfig extends Partial<BmcSessionConfig> {
  workspaceTargetId?: string;
  host: string;
  port: number;
  protocol: Protocol;
  username: string;
  password: string;
  credential_profile_id?: string;
  transfer_mode?: "scp";
  saveAsSession: boolean;
  serial_baud_rate: number;
}

function hasOwnSetting<T extends object>(value: T | undefined, key: PropertyKey): boolean {
  return value !== undefined && Object.prototype.hasOwnProperty.call(value, key);
}

export function QuickConnect({ onConnect, onCancel, initialConfig }: QuickConnectProps) {
  const { t } = useTranslation();
  const credentials = useSessionStore((state) => state.credentials);
  const passwordCredentials = credentials.filter((credential) => credential.authentication_method === "password");
  const defaults = useSettingsStore.getState();
  const defaultProtocol = defaults.defaultProtocol.toLowerCase() as "ssh" | "telnet" | "serial";
  const hasInitialCredentialProfile = hasOwnSetting(initialConfig, "credential_profile_id");
  const requestedCredentialProfileId = hasInitialCredentialProfile
    ? initialConfig?.credential_profile_id
    : defaults.defaultQuickConnectCredentialProfileId;
  const defaultCredential = (initialConfig?.protocol ?? defaultProtocol) === "ssh"
    ? passwordCredentials.find((credential) => credential.id === requestedCredentialProfileId)
    : undefined;
  const initialUsername = hasOwnSetting(initialConfig, "username")
    ? initialConfig?.username || ""
    : defaultCredential?.username || (hasInitialCredentialProfile ? "" : defaults.defaultQuickConnectUsername);
  const remainingInitialConfig = { ...initialConfig };
  delete remainingInitialConfig.username;
  delete remainingInitialConfig.credential_profile_id;
  const [config, setConfig] = useState<QuickConnectConfig>({
    host: "",
    port: defaultProtocol === "telnet" ? defaults.defaultTelnetPort : defaultProtocol === "serial" ? 0 : defaults.defaultSshPort,
    protocol: defaultProtocol,
    username: initialUsername,
    password: "",
    credential_profile_id: defaultCredential?.id,
    saveAsSession: false,
    serial_baud_rate: 9600,
    ...remainingInitialConfig,
  });
  const [showTelnetWarning, setShowTelnetWarning] = useState(false);

  const handleConnect = () => {
    if (config.protocol === "telnet" && !showTelnetWarning) {
      setShowTelnetWarning(true);
      return;
    }
    onConnect(config);
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && config.host.trim()) {
      e.preventDefault();
      handleConnect();
    }
  };

  const handleProtocolChange = (mode: Protocol | "scp") => {
    const protocol = mode === "scp" ? "ssh" : mode;
    const settings = useSettingsStore.getState();
    const ports = { ssh: settings.defaultSshPort, telnet: settings.defaultTelnetPort, serial: 0, bmc: 443, vnc: 5900 };
    setConfig((prev) => ({ ...prev, protocol, port: ports[protocol], transfer_mode: mode === "scp" ? "scp" : undefined, credential_profile_id: protocol === "ssh" ? prev.credential_profile_id : undefined, ...(protocol === "serial" ? { serial_baud_rate: prev.serial_baud_rate || 9600 } : {}), ...(protocol === "bmc" ? { bmc_use_https: true, bmc_viewer_mode: "web", bmc_timeout_seconds: 30, bmc_redfish_enabled: true, bmc_cookie_persistence: "tab" } : {}) }));
    setShowTelnetWarning(false);
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-2 sm:p-4">
      <div className="w-full max-w-md max-h-[calc(100vh-1rem)] sm:max-h-[90vh] bg-dock-sidebar border border-dock-border rounded-lg shadow-2xl overflow-hidden">
        <div className="flex items-center justify-between px-5 py-3 border-b border-dock-border">
          <h2 className="text-sm font-semibold text-dock-text">
            {t("home.quickConnect")}
          </h2>
          <button onClick={onCancel} className="text-dock-text-muted hover:text-dock-text">
            <X size={16} />
          </button>
        </div>

        <div className="p-5 space-y-4 max-h-[calc(90vh-49px)] overflow-y-auto">
          {/* Protocol */}
          <div className="flex flex-wrap gap-1">
            {(["ssh", "scp", "telnet", "serial", "bmc", "vnc"] as const).map((p) => (
              <button
                key={p}
                type="button"
                onClick={() => handleProtocolChange(p)}
                className={`px-3 py-1.5 rounded text-xs font-medium transition-colors ${
                  (p === "scp" ? config.transfer_mode === "scp" : config.protocol === p && !config.transfer_mode)
                    ? "bg-dock-accent text-white"
                    : "bg-dock-surface text-dock-text-muted hover:text-dock-text"
                }`}
              >
                {p.toUpperCase()}
              </button>
            ))}
          </div>

          {config.transfer_mode === "scp" && (
            <div className="rounded border border-dock-accent/30 bg-dock-accent/10 p-3 text-xs leading-5 text-dock-text-muted">
              {t("quickConnect.scpNotice")}
            </div>
          )}

          {/* Telnet warning */}
          {showTelnetWarning && (
            <div className="flex items-start gap-2 p-3 rounded bg-dock-warning/10 border border-dock-warning/30">
              <AlertTriangle size={14} className="text-dock-warning flex-shrink-0 mt-0.5" />
              <div className="text-xs text-dock-warning">
                <p className="font-medium mb-1">Telnet is insecure</p>
                <p className="text-dock-text-muted">
                  Traffic is unencrypted. Credentials may be exposed on the network. Use SSH where available.
                </p>
                <div className="flex gap-2 mt-2">
                  <button
                    onClick={() => onConnect(config)}
                    className="px-2 py-1 rounded bg-dock-warning/20 text-dock-warning text-xs hover:bg-dock-warning/30"
                  >
                    Connect anyway
                  </button>
                  <button
                    onClick={() => { handleProtocolChange("ssh"); }}
                    className="px-2 py-1 rounded bg-dock-surface text-dock-text-muted text-xs hover:text-dock-text"
                  >
                    Switch to SSH
                  </button>
                </div>
              </div>
            </div>
          )}

          {config.protocol === "vnc" && (
            <div className="rounded border border-cyan-400/30 bg-cyan-400/10 p-3 text-xs leading-5 text-dock-text-muted">
              Opens the VM desktop in RealVNC Viewer. Use the VNC server port, normally 5900. Select Remember password in Viewer once to sign in automatically on future connections.
            </div>
          )}

          {config.protocol === "serial" && (
            <SerialConnectionFields
              portName={config.host}
              baudRate={config.serial_baud_rate}
              onPortNameChange={(host) => setConfig((previous) => ({ ...previous, host }))}
              onBaudRateChange={(serial_baud_rate) => setConfig((previous) => ({ ...previous, serial_baud_rate }))}
            />
          )}

          {/* Host */}
          {config.protocol !== "serial" && (
            <div>
              <label className="block text-xs text-dock-text-muted mb-1.5">
                {t("session.host")}
              </label>
              <input
                type="text"
                value={config.host}
                onChange={(e) => setConfig((p) => ({ ...p, host: e.target.value }))}
                onKeyDown={handleKeyDown}
                placeholder="192.168.1.1 or hostname"
                autoFocus
                className="w-full px-3 py-2 rounded bg-dock-bg border border-dock-border text-xs text-dock-text placeholder-dock-text-muted focus:border-dock-accent focus:outline-none"
              />
            </div>
          )}

          {/* Port */}
          {config.protocol !== "serial" && (
            <div>
              <label className="block text-xs text-dock-text-muted mb-1.5">
                {t("session.port")}
              </label>
              <input
                type="number"
                value={config.port}
                onChange={(e) => setConfig((p) => ({ ...p, port: parseInt(e.target.value) || 0 }))}
                className="w-full px-3 py-2 rounded bg-dock-bg border border-dock-border text-xs text-dock-text focus:border-dock-accent focus:outline-none"
              />
            </div>
          )}

          {config.protocol === "ssh" && (
            <div>
              <label className="block text-xs text-dock-text-muted mb-1.5" htmlFor="quick-connect-credential">
                {t("sshAuth.credentialProfile")}
              </label>
              <select
                id="quick-connect-credential"
                value={config.credential_profile_id || ""}
                onChange={(event) => {
                  const credential = passwordCredentials.find((item) => item.id === event.target.value);
                  setConfig((previous) => ({
                    ...previous,
                    credential_profile_id: credential?.id,
                    username: credential?.username || previous.username,
                    password: "",
                  }));
                }}
                className="w-full px-3 py-2 rounded bg-dock-bg border border-dock-border text-xs text-dock-text focus:border-dock-accent focus:outline-none"
              >
                <option value="">{t("quickConnect.enterManually")}</option>
                {passwordCredentials.map((credential) => (
                  <option key={credential.id} value={credential.id}>{credential.name} ({credential.username})</option>
                ))}
              </select>
              {passwordCredentials.length === 0 && <p className="mt-1 text-[10px] text-dock-text-muted">{t("quickConnect.noSavedCredentials")}</p>}
            </div>
          )}

          {/* Username */}
          {config.protocol !== "vnc" && <div>
            <label className="block text-xs text-dock-text-muted mb-1.5">
              {t("session.username")}
            </label>
            <input
              type="text"
              value={config.username}
              onChange={(e) => setConfig((p) => ({ ...p, username: e.target.value }))}
              disabled={Boolean(config.credential_profile_id)}
              onKeyDown={handleKeyDown}
              placeholder="(optional - SSH will prompt if needed)"
              className="w-full px-3 py-2 rounded bg-dock-bg border border-dock-border text-xs text-dock-text placeholder-dock-text-muted focus:border-dock-accent focus:outline-none"
            />
          </div>}

          {/* Password */}
          {((config.protocol === "ssh" && !config.credential_profile_id) || config.protocol === "bmc") && (
            <div>
              <label className="block text-xs text-dock-text-muted mb-1.5">
                {t("session.password")}
              </label>
              <input
                type="password"
                value={config.password}
                onChange={(e) => setConfig((p) => ({ ...p, password: e.target.value }))}
                onKeyDown={handleKeyDown}
                placeholder="Enter password"
                className="w-full px-3 py-2 rounded bg-dock-bg border border-dock-border text-xs text-dock-text placeholder-dock-text-muted focus:border-dock-accent focus:outline-none"
              />
            </div>
          )}

          {config.protocol === "bmc" && (
            <BmcSessionFields value={config} onChange={(patch) => setConfig((previous) => ({ ...previous, ...patch }))} />
          )}

          {/* Save option */}
          <label className="flex items-center gap-2 text-xs text-dock-text-muted cursor-pointer">
            <input
              type="checkbox"
              checked={config.saveAsSession}
              onChange={(e) => setConfig((p) => ({ ...p, saveAsSession: e.target.checked }))}
              className="rounded border-dock-border"
            />
            Save as session after connecting
          </label>

          {/* Actions */}
          <div className="flex justify-end gap-2 pt-2 border-t border-dock-border">
            <button
              onClick={onCancel}
              className="px-4 py-2 rounded text-xs text-dock-text-muted hover:text-dock-text bg-dock-surface hover:bg-dock-border transition-colors"
            >
              {t("session.cancel")}
            </button>
            <button
              onClick={handleConnect}
              disabled={!config.host.trim()}
              className="px-4 py-2 rounded text-xs text-white bg-dock-accent hover:bg-dock-accent-hover transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {t("session.connect")}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
