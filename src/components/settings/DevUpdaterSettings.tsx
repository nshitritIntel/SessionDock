import { useEffect, useState } from "react";
import { Download, KeyRound, RefreshCw, Trash2 } from "lucide-react";
import {
  checkDevUpdate,
  configureDevUpdaterToken,
  deleteDevUpdaterToken,
  getDevUpdaterStatus,
  installDevUpdate,
  type DevUpdateMetadata,
  type DevUpdaterStatus,
} from "../../api/commands";
import { useAppStore } from "../../stores/appStore";
import { useToastStore } from "../../stores/toastStore";

type BusyAction = "save" | "delete" | "check" | "install";

export function DevUpdaterSettings() {
  const [status, setStatus] = useState<DevUpdaterStatus | null>(null);
  const [token, setToken] = useState("");
  const [availableUpdate, setAvailableUpdate] =
    useState<DevUpdateMetadata | null>(null);
  const [busyAction, setBusyAction] = useState<BusyAction | null>(null);
  const addToast = useToastStore((state) => state.addToast);
  const activeSessionCount = useAppStore(
    (state) =>
      state.tabs.filter(
        (tab) => tab.status === "connected" || tab.status === "connecting",
      ).length,
  );

  useEffect(() => {
    let active = true;
    getDevUpdaterStatus()
      .then((nextStatus) => {
        if (active) setStatus(nextStatus);
      })
      .catch((error) => {
        if (active)
          addToast("error", `Could not load Dev update status: ${String(error)}`);
      });
    return () => {
      active = false;
    };
  }, [addToast]);

  const runAction = async (
    action: BusyAction,
    operation: () => Promise<void>,
  ) => {
    setBusyAction(action);
    try {
      await operation();
    } catch (error) {
      addToast("error", `Dev update ${action} failed: ${String(error)}`);
    } finally {
      setBusyAction(null);
    }
  };

  const saveToken = () => {
    const submittedToken = token;
    setToken("");
    void runAction("save", async () => {
      await configureDevUpdaterToken(submittedToken);
      setStatus((current) =>
        current ? { ...current, tokenConfigured: true } : current,
      );
      addToast("success", "Private Dev update access saved to the OS vault");
    });
  };

  const deleteToken = () => {
    if (!window.confirm("Remove private Dev update access from the OS vault?"))
      return;
    void runAction("delete", async () => {
      await deleteDevUpdaterToken();
      setStatus((current) =>
        current ? { ...current, tokenConfigured: false } : current,
      );
      setAvailableUpdate(null);
      addToast("success", "Private Dev update access removed");
    });
  };

  const checkForUpdate = () => {
    setAvailableUpdate(null);
    void runAction("check", async () => {
      const update = await checkDevUpdate();
      setAvailableUpdate(update);
      addToast(
        update ? "info" : "success",
        update
          ? `SessionDock Dev ${update.version} is available`
          : "SessionDock Dev is up to date",
      );
    });
  };

  const installUpdate = () => {
    if (!availableUpdate) return;
    const sessionWarning =
      activeSessionCount > 0
        ? ` This will close ${activeSessionCount} active terminal session${activeSessionCount === 1 ? "" : "s"}.`
        : "";
    if (
      !window.confirm(
        `Install SessionDock Dev ${availableUpdate.version} and restart?${sessionWarning}`,
      )
    )
      return;

    void runAction("install", async () => {
      await installDevUpdate(availableUpdate.version);
    });
  };

  const ready = Boolean(
    status?.enabled && status.publicKeyConfigured && status.tokenConfigured,
  );

  return (
    <section className="space-y-3 rounded border border-dock-border bg-dock-surface/40 p-3">
      <div>
        <h3 className="text-xs font-medium text-dock-text">
          Private Dev updates
        </h3>
        <p className="mt-1 text-[11px] text-dock-text-muted">
          {status === null
            ? "Loading update configuration..."
            : !status.enabled
              ? "Disabled in this build"
              : !status.publicKeyConfigured
                ? "Dev signing key not configured in this build"
                : status.tokenConfigured
                  ? `Access saved for ${status.repository}`
                  : "Private repository access required"}
        </p>
      </div>

      {status?.enabled && status.publicKeyConfigured && (
        <div className="space-y-2">
          <label className="block text-[11px] text-dock-text-muted">
            Fine-grained read-only GitHub token
            <input
              type="password"
              value={token}
              autoComplete="off"
              spellCheck={false}
              onChange={(event) => setToken(event.target.value)}
              className="mt-1 w-full rounded border border-dock-border bg-dock-bg px-2.5 py-2 font-mono text-xs text-dock-text outline-none focus:border-dock-accent"
            />
          </label>
          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={saveToken}
              disabled={!token || busyAction !== null}
              className="inline-flex items-center gap-1.5 rounded bg-dock-accent px-3 py-2 text-xs font-medium text-white hover:bg-dock-accent-hover disabled:cursor-not-allowed disabled:opacity-50"
            >
              <KeyRound size={13} />
              Save access
            </button>
            {status.tokenConfigured && (
              <button
                type="button"
                onClick={deleteToken}
                disabled={busyAction !== null}
                className="inline-flex items-center gap-1.5 rounded border border-dock-border px-3 py-2 text-xs text-dock-text-muted hover:text-dock-text disabled:opacity-50"
              >
                <Trash2 size={13} />
                Remove access
              </button>
            )}
          </div>
        </div>
      )}

      <button
        type="button"
        onClick={checkForUpdate}
        disabled={!ready || busyAction !== null}
        className="inline-flex items-center gap-1.5 rounded border border-dock-border px-3 py-2 text-xs text-dock-text hover:bg-dock-surface disabled:cursor-not-allowed disabled:opacity-50"
      >
        <RefreshCw
          size={13}
          className={busyAction === "check" ? "animate-spin" : undefined}
        />
        Check for Dev updates
      </button>

      {availableUpdate && (
        <div className="space-y-2 border-t border-dock-border pt-3">
          <p className="text-xs font-medium text-dock-text">
            SessionDock Dev {availableUpdate.version}
          </p>
          {availableUpdate.notes && (
            <p className="max-h-24 overflow-y-auto whitespace-pre-wrap text-[11px] text-dock-text-muted">
              {availableUpdate.notes}
            </p>
          )}
          <button
            type="button"
            onClick={installUpdate}
            disabled={busyAction !== null}
            className="inline-flex items-center gap-1.5 rounded bg-dock-accent px-3 py-2 text-xs font-medium text-white hover:bg-dock-accent-hover disabled:opacity-50"
          >
            <Download size={13} />
            Install and restart
          </button>
        </div>
      )}
    </section>
  );
}