import { useState } from "react";
import { KeyRound, Play, ShieldAlert, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { nativeInvoke } from "../../api/native";
import { useToastStore } from "../../stores/toastStore";

interface VaultCommandPanelProps {
  tabId: string;
  onClose: () => void;
  inline?: boolean;
}

interface VaultCommandInspection {
  referenceCount: number;
  usesPassword: boolean;
}

interface VaultCommandResult {
  status: "completed" | "failed" | "cancelled";
  exitCode?: number;
  truncated: boolean;
  error?: string;
}

export function VaultCommandPanel({ tabId, onClose, inline = false }: VaultCommandPanelProps) {
  const { t } = useTranslation();
  const addToast = useToastStore((state) => state.addToast);
  const [template, setTemplate] = useState("");
  const [inspection, setInspection] = useState<VaultCommandInspection>();
  const [acknowledgedExposure, setAcknowledgedExposure] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string>();

  const inspect = async () => {
    setLoading(true);
    setError(undefined);
    try {
      const result = await nativeInvoke<VaultCommandInspection>("inspect_vault_command", { template });
      setInspection(result);
      setAcknowledgedExposure(false);
    } catch (inspectionError) {
      setInspection(undefined);
      setError(String(inspectionError));
    } finally {
      setLoading(false);
    }
  };

  const execute = async () => {
    setLoading(true);
    setError(undefined);
    try {
      const result = await nativeInvoke<VaultCommandResult>("execute_vault_command", {
        request: {
          tabId,
          template,
          acknowledgeRemoteArgumentExposure: acknowledgedExposure,
        },
      });
      if (result.status === "completed") {
        addToast("success", t("vaultCommand.completed"), 2500);
        setTemplate("");
        setInspection(undefined);
        setAcknowledgedExposure(false);
      } else {
        setError(result.error ?? t("vaultCommand.failed", { status: result.status }));
      }
    } catch (executionError) {
      setError(String(executionError));
    } finally {
      setLoading(false);
    }
  };

  const updateTemplate = (value: string) => {
    setTemplate(value);
    setInspection(undefined);
    setAcknowledgedExposure(false);
    setError(undefined);
  };
  if (inline) {
    return (
      <section className="flex-shrink-0 border-b border-dock-border bg-dock-sidebar px-2 py-2" aria-label={t("vaultCommand.title")}>
        <div className="flex items-center gap-2">
          <KeyRound size={13} className="flex-shrink-0 text-dock-accent" />
          <label className="sr-only" htmlFor={`vault-command-inline-${tabId}`}>{t("vaultCommand.template")}</label>
          <input
            id={`vault-command-inline-${tabId}`}
            value={template}
            onChange={(event) => updateTemplate(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter" && !inspection && template.trim() && !loading) void inspect();
            }}
            maxLength={8192}
            dir="ltr"
            autoFocus
            placeholder="ipmitool -U $(vault lab.username) -P $(vault lab.password) fru"
            className="h-7 min-w-0 flex-1 rounded border border-dock-border bg-dock-bg px-2 font-mono text-[10px] text-dock-text outline-none focus:border-dock-accent"
          />
          {!inspection ? (
            <button type="button" onClick={() => void inspect()} disabled={!template.trim() || loading} className="h-7 rounded border border-dock-border px-2 text-[10px] font-medium text-dock-text hover:bg-dock-surface-hover disabled:opacity-40">
              {loading ? t("vaultCommand.inspecting") : t("vaultCommand.review")}
            </button>
          ) : (
            <button type="button" onClick={() => void execute()} disabled={loading || (inspection.usesPassword && !acknowledgedExposure)} className="flex h-7 items-center gap-1 rounded bg-dock-accent px-2 text-[10px] font-semibold text-white disabled:opacity-40">
              <Play size={11} />{loading ? t("vaultCommand.executing") : t("vaultCommand.execute")}
            </button>
          )}
          <button type="button" onClick={onClose} className="p-1 text-dock-text-muted hover:text-dock-text" title={t("vaultCommand.close")} aria-label={t("vaultCommand.close")}><X size={13} /></button>
        </div>
        {inspection?.usesPassword && (
          <label className="mt-2 flex items-start gap-2 text-[10px] leading-4 text-amber-300">
            <input type="checkbox" checked={acknowledgedExposure} onChange={(event) => setAcknowledgedExposure(event.target.checked)} className="mt-0.5 accent-dock-accent" />
            <span><ShieldAlert size={12} className="me-1 inline" />{t("vaultCommand.remoteExposureWarning")}</span>
          </label>
        )}
        {inspection && !inspection.usesPassword && <p className="mt-1 text-[9px] text-dock-text-muted">{t("vaultCommand.referenceCount", { count: inspection.referenceCount })}</p>}
        {error && <div role="alert" className="mt-2 border border-red-500/30 bg-red-500/10 px-2 py-1.5 text-[10px] text-red-400 break-words">{error}</div>}
      </section>
    );
  }
  return (
    <aside className="flex h-full w-[420px] min-w-[340px] max-w-[55vw] flex-col border-s border-dock-border bg-dock-sidebar" aria-label={t("vaultCommand.title")}>
      <div className="flex h-9 flex-shrink-0 items-center gap-1 border-b border-dock-border px-2">
        <KeyRound size={14} className="text-dock-accent" />
        <h2 className="flex-1 text-xs font-semibold text-dock-text">{t("vaultCommand.title")}</h2>
        <button type="button" onClick={onClose} className="p-1 text-dock-text-muted hover:text-dock-text" title={t("vaultCommand.close")} aria-label={t("vaultCommand.close")}><X size={13} /></button>
      </div>

      <div className="min-h-0 flex-1 overflow-auto p-3">
        <label className="block text-[10px] font-semibold uppercase text-dock-text-muted" htmlFor={`vault-command-${tabId}`}>{t("vaultCommand.template")}</label>
        <textarea
          id={`vault-command-${tabId}`}
          value={template}
          onChange={(event) => updateTemplate(event.target.value)}
          maxLength={8192}
          rows={5}
          dir="ltr"
          placeholder="sudo ipmitool -U $(vault hls3.username) -P $(vault hls3.password) fru"
          className="mt-2 w-full resize-y rounded border border-dock-border bg-dock-bg px-2 py-1.5 font-mono text-[11px] leading-4 text-dock-text outline-none focus:border-dock-accent"
        />
        <p className="mt-2 font-mono text-[9px] leading-4 text-dock-text-muted" dir="ltr">$(vault name.username) · $(vault name.password)</p>
        <p className="font-mono text-[9px] leading-4 text-dock-text-muted" dir="ltr">$(vault "Name with spaces".password)</p>

        {!inspection && (
          <button type="button" onClick={() => void inspect()} disabled={!template.trim() || loading} className="mt-3 h-8 w-full border border-dock-border text-[10px] font-medium text-dock-text hover:bg-dock-surface-hover disabled:opacity-40">
            {loading ? t("vaultCommand.inspecting") : t("vaultCommand.review")}
          </button>
        )}

        {inspection && (
          <div className="mt-3 border-t border-dock-border pt-3">
            <p className="text-[10px] text-dock-text-muted">{t("vaultCommand.referenceCount", { count: inspection.referenceCount })}</p>
            {inspection.usesPassword && (
              <label className="mt-3 flex items-start gap-2 text-[10px] leading-4 text-amber-300">
                <input type="checkbox" checked={acknowledgedExposure} onChange={(event) => setAcknowledgedExposure(event.target.checked)} className="mt-0.5 accent-dock-accent" />
                <span><ShieldAlert size={12} className="me-1 inline" />{t("vaultCommand.remoteExposureWarning")}</span>
              </label>
            )}
            <button type="button" onClick={() => void execute()} disabled={loading || (inspection.usesPassword && !acknowledgedExposure)} className="mt-3 flex h-8 w-full items-center justify-center gap-1 bg-dock-accent text-[10px] font-semibold text-white hover:brightness-110 disabled:opacity-40">
              <Play size={12} />{loading ? t("vaultCommand.executing") : t("vaultCommand.execute")}
            </button>
          </div>
        )}

        {error && <div role="alert" className="mt-3 border border-red-500/30 bg-red-500/10 px-2 py-2 text-[10px] text-red-400 break-words">{error}</div>}
      </div>
    </aside>
  );
}