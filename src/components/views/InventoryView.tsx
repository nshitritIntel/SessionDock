import { useDeferredValue, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Cable, Check, Edit3, Plus, RefreshCw, Search, ServerCog, Trash2, X } from "lucide-react";
import {
  configureInventorySource,
  createSession,
  deleteInventorySource,
  getInventoryDevices,
  getInventorySources,
  testInventorySource,
  type InventoryDevice,
  type DeviceNotePriority,
  type InventorySource,
} from "../../api/commands";
import { useSessionStore } from "../../stores/sessionStore";
import { useToastStore } from "../../stores/toastStore";
import { NotePriorityBadge } from "../NotePriorityBadge";

interface InventoryViewProps {
  onConnect: (device: InventoryDevice) => void;
}

export function InventoryView({ onConnect }: InventoryViewProps) {
  const { t } = useTranslation();
  const addToast = useToastStore((state) => state.addToast);
  const sessions = useSessionStore((state) => state.sessions);
  const addSession = useSessionStore((state) => state.addSession);
  const [sources, setSources] = useState<InventorySource[]>([]);
  const [selectedSourceId, setSelectedSourceId] = useState("");
  const [devices, setDevices] = useState<InventoryDevice[]>([]);
  const [levels, setLevels] = useState<Record<string, DeviceNotePriority[]>>({});
  const [total, setTotal] = useState(0);
  const [truncated, setTruncated] = useState(false);
  const [query, setQuery] = useState("");
  const deferredQuery = useDeferredValue(query.trim());
  const [loadingSources, setLoadingSources] = useState(true);
  const [loadingDevices, setLoadingDevices] = useState(false);
  const [testingId, setTestingId] = useState<string | null>(null);
  const [formOpen, setFormOpen] = useState(false);
  const [editing, setEditing] = useState<InventorySource | null>(null);
  const [sourceName, setSourceName] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [token, setToken] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    let cancelled = false;
    setLoadingSources(true);
    void getInventorySources()
      .then((result) => {
        if (cancelled) return;
        setSources(result);
        setSelectedSourceId((current) => result.some((source) => source.id === current) ? current : result[0]?.id ?? "");
      })
      .catch((error) => {
        if (!cancelled) addToast("error", `${t("inventory.loadSourcesFailed")}: ${String(error)}`);
      })
      .finally(() => { if (!cancelled) setLoadingSources(false); });
    return () => { cancelled = true; };
  }, [addToast, t]);

  useEffect(() => {
    if (!selectedSourceId) {
      setDevices([]);
      setTotal(0);
      setTruncated(false);
      return;
    }
    let cancelled = false;
    setLoadingDevices(true);
    setDevices([]);
    setLevels({});
    setTotal(0);
    setTruncated(false);
    void getInventoryDevices(selectedSourceId, deferredQuery || undefined)
      .then((page) => {
        if (cancelled) return;
        if (page.targets) useSessionStore.getState().mergeTargets(page.targets);
        const ids = new Map(page.targets?.map(target => [target.inventory_external_id, target.id]));
        setDevices(page.devices.map(device => ids.has(device.externalId) ? { ...device, workspaceTargetId: ids.get(device.externalId) } : device));
        setLevels(page.notePriorities ?? {});
        setTotal(page.total);
        setTruncated(page.truncated);
      })
      .catch((error) => {
        if (!cancelled) addToast("error", `${t("inventory.loadDevicesFailed")}: ${String(error)}`);
      })
      .finally(() => { if (!cancelled) setLoadingDevices(false); });
    return () => { cancelled = true; };
  }, [addToast, deferredQuery, selectedSourceId, t]);

  const openCreate = () => {
    setEditing(null);
    setSourceName("");
    setBaseUrl("");
    setToken("");
    setFormOpen(true);
  };

  const openEdit = (source: InventorySource) => {
    setEditing(source);
    setSourceName(source.name);
    setBaseUrl(source.baseUrl);
    setToken("");
    setFormOpen(true);
  };

  const closeForm = () => {
    setFormOpen(false);
    setEditing(null);
    setToken("");
  };

  const saveSource = async () => {
    if (!sourceName.trim() || !baseUrl.trim() || (!editing && !token)) return;
    setSaving(true);
    try {
      const saved = await configureInventorySource({
        id: editing?.id,
        name: sourceName,
        baseUrl,
        token: token || undefined,
      });
      setSources((current) => editing
        ? current.map((source) => source.id === saved.id ? saved : source)
        : [...current, saved].sort((first, second) => first.name.localeCompare(second.name)));
      setSelectedSourceId(saved.id);
      closeForm();
      addToast("success", editing ? t("inventory.sourceUpdated") : t("inventory.sourceAdded"));
    } catch (error) {
      addToast("error", `${t("inventory.saveSourceFailed")}: ${String(error)}`);
    } finally {
      setToken("");
      setSaving(false);
    }
  };

  const testSource = async (source: InventorySource) => {
    setTestingId(source.id);
    try {
      const result = await testInventorySource(source.id);
      setSources((current) => current.map((item) => item.id === source.id
        ? { ...item, lastVerifiedAt: result.verifiedAt }
        : item));
      addToast("success", t("inventory.testSucceeded", { count: result.visibleDeviceCount }));
    } catch (error) {
      addToast("error", `${t("inventory.testFailed")}: ${String(error)}`);
    } finally {
      setTestingId(null);
    }
  };

  const removeSource = async (source: InventorySource) => {
    if (!window.confirm(t("inventory.deleteCatalogConfirm", { name: source.name }))) return;
    try {
      await deleteInventorySource(source.id);
      useSessionStore.setState(state => ({ sessions: state.sessions.filter(session => session.inventory_source_id !== source.id) }));
      const remaining = sources.filter((item) => item.id !== source.id);
      setSources(remaining);
      setSelectedSourceId(remaining[0]?.id ?? "");
      addToast("success", t("inventory.sourceDeleted"));
    } catch (error) {
      addToast("error", `${t("inventory.deleteFailed")}: ${String(error)}`);
    }
  };

  const importDevice = async (device: InventoryDevice) => {
    if (!device.host) return;
    try {
      const session = await createSession({
        name: device.name,
        host: device.host,
        port: 22,
        protocol: "ssh",
        authentication_method: "manual",
        favorite: false,
        connection_timeout: 30,
        keepalive_interval: 60,
        device_type: device.deviceType ?? device.role,
        vendor: device.vendor,
        model: device.model,
        description: [device.site, device.rack].filter(Boolean).join(" · ") || undefined,
        tags: device.tags,
      });
      addSession(session);
      addToast("success", t("inventory.imported", { name: device.name }));
    } catch (error) {
      addToast("error", `${t("inventory.importFailed")}: ${String(error)}`);
    }
  };

  const selectedSource = sources.find((source) => source.id === selectedSourceId);
  const existingHosts = new Set(sessions.filter(session => !session.inventory_source_id).map((session) => session.host.toLocaleLowerCase()));

  return (
    <div className="flex h-full overflow-hidden bg-dock-bg">
      <aside className="flex w-72 shrink-0 flex-col border-e border-dock-border bg-dock-sidebar/40">
        <div className="flex items-center justify-between border-b border-dock-border px-4 py-3">
          <div>
            <h1 className="text-[13px] font-semibold text-dock-text">{t("inventory.sources")}</h1>
            <p className="text-[10px] text-dock-text-muted">{t("inventory.readOnly")}</p>
          </div>
          <button type="button" onClick={openCreate} className="rounded p-1.5 text-dock-text-muted hover:bg-dock-surface hover:text-dock-text" title={t("inventory.addSource")} aria-label={t("inventory.addSource")}>
            <Plus size={14} />
          </button>
        </div>
        <div className="flex-1 overflow-y-auto p-2">
          {loadingSources ? (
            <p className="px-2 py-4 text-[11px] text-dock-text-muted">{t("inventory.loadingSources")}</p>
          ) : sources.length === 0 ? (
            <button type="button" onClick={openCreate} className="w-full border border-dashed border-dock-border px-3 py-6 text-center text-[11px] text-dock-text-muted hover:border-dock-accent hover:text-dock-text">
              <ServerCog className="mx-auto mb-2" size={20} />
              {t("inventory.noSources")}
            </button>
          ) : sources.map((source) => (
            <div key={source.id} className={`mb-1 border-s-2 ${source.id === selectedSourceId ? "border-dock-accent bg-dock-accent/10" : "border-transparent hover:bg-dock-surface"}`}>
              <button type="button" onClick={() => setSelectedSourceId(source.id)} className="w-full px-3 py-2 text-start">
                <span className="block truncate text-[12px] font-medium text-dock-text">{source.name}</span>
                <span className="block truncate text-[10px] text-dock-text-muted" dir="ltr">{source.baseUrl}</span>
              </button>
              <div className="flex items-center gap-1 px-2 pb-2">
                <button type="button" onClick={() => void testSource(source)} disabled={testingId !== null} className="rounded p-1 text-dock-text-muted hover:text-dock-accent" title={t("inventory.test")} aria-label={t("inventory.test")}>
                  {testingId === source.id ? <RefreshCw className="animate-spin" size={12} /> : <Check size={12} />}
                </button>
                <button type="button" onClick={() => openEdit(source)} className="rounded p-1 text-dock-text-muted hover:text-dock-text" title={t("inventory.edit")} aria-label={t("inventory.edit")}><Edit3 size={12} /></button>
                <button type="button" onClick={() => void removeSource(source)} className="rounded p-1 text-dock-text-muted hover:text-red-400" title={t("inventory.delete")} aria-label={t("inventory.delete")}><Trash2 size={12} /></button>
                {source.lastVerifiedAt && <span className="ms-auto text-[9px] text-dock-success">{t("inventory.verified")}</span>}
              </div>
            </div>
          ))}
        </div>
      </aside>

      <section className="min-w-0 flex-1 overflow-hidden">
        <header className="flex flex-wrap items-center gap-3 border-b border-dock-border px-5 py-3">
          <div className="min-w-44 flex-1">
            <h2 className="text-[14px] font-semibold text-dock-text">{selectedSource?.name ?? t("inventory.title")}</h2>
            <p className="text-[10px] text-dock-text-muted">{t("inventory.deviceCount", { count: total })}{truncated ? ` · ${t("inventory.resultsLimited")}` : ""}</p>
          </div>
          <label className="relative w-full max-w-sm">
            <Search className="pointer-events-none absolute start-3 top-2.5 text-dock-text-muted" size={13} />
            <input value={query} onChange={(event) => setQuery(event.target.value)} maxLength={200} disabled={!selectedSourceId} aria-label={t("inventory.search")} placeholder={t("inventory.search")} className="h-8 w-full rounded-md border border-dock-border bg-dock-sidebar ps-9 pe-3 text-[12px] text-dock-text outline-none focus:border-dock-accent disabled:opacity-50" />
          </label>
        </header>

        <div className="h-[calc(100%-57px)] overflow-auto p-5">
          {!selectedSourceId ? (
            <p className="py-16 text-center text-[12px] text-dock-text-muted">{t("inventory.selectSource")}</p>
          ) : loadingDevices ? (
            <p className="py-16 text-center text-[12px] text-dock-text-muted">{t("inventory.loadingDevices")}</p>
          ) : devices.length === 0 ? (
            <p className="py-16 text-center text-[12px] text-dock-text-muted">{t("inventory.noDevices")}</p>
          ) : (
            <table className="w-full min-w-[760px] border-collapse text-start text-[11px]">
              <thead className="sticky top-0 bg-dock-bg text-dock-text-muted">
                <tr className="border-b border-dock-border">
                  <th className="px-3 py-2 text-start font-medium">{t("inventory.device")}</th>
                  <th className="px-3 py-2 text-start font-medium">{t("inventory.address")}</th>
                  <th className="px-3 py-2 text-start font-medium">{t("inventory.platform")}</th>
                  <th className="px-3 py-2 text-start font-medium">{t("inventory.location")}</th>
                  <th className="px-3 py-2 text-start font-medium">{t("inventory.status")}</th>
                  <th className="px-3 py-2 text-start font-medium">{t("notes.priority")}</th>
                  <th className="px-3 py-2 text-end font-medium">{t("inventory.actions")}</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-dock-border">
                {devices.map((device) => {
                  const imported = Boolean(device.host && existingHosts.has(device.host.toLocaleLowerCase()));
                  return (
                    <tr key={device.externalId} className="hover:bg-dock-surface/50">
                      <td className="px-3 py-2.5"><span className="block font-medium text-dock-text">{device.name}</span><span className="text-[9px] text-dock-text-muted">{device.role ?? device.deviceType ?? "—"}</span></td>
                      <td className="px-3 py-2.5 font-mono text-dock-text-muted" dir="ltr">{device.host ?? "—"}</td>
                      <td className="px-3 py-2.5 text-dock-text-muted">{[device.vendor, device.model].filter(Boolean).join(" · ") || "—"}</td>
                      <td className="px-3 py-2.5 text-dock-text-muted">{[device.site, device.rack].filter(Boolean).join(" · ") || "—"}</td>
                      <td className="px-3 py-2.5 text-dock-text-muted">{device.status ?? "—"}</td>
                      <td className="px-3 py-2.5"><div className="flex flex-wrap gap-1">{(["critical", "high", "normal", "low"] as const).filter(priority => levels[device.externalId]?.includes(priority)).map(priority => <NotePriorityBadge key={priority} priority={priority} />)}</div></td>
                      <td className="px-3 py-2.5">
                        <div className="flex justify-end gap-1.5">
                          <button type="button" onClick={() => onConnect(device)} disabled={!device.host} className="inline-flex items-center gap-1 rounded bg-dock-accent/10 px-2 py-1 text-dock-accent hover:bg-dock-accent/20 disabled:opacity-40"><Cable size={11} /> {t("inventory.connect")}</button>
                          <button type="button" onClick={() => void importDevice(device)} disabled={!device.host || imported} className="rounded bg-dock-surface px-2 py-1 text-dock-text-muted hover:text-dock-text disabled:opacity-40">{imported ? t("inventory.importedAlready") : t("inventory.import")}</button>
                        </div>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </div>
      </section>

      {formOpen && (
        <div className="fixed inset-0 z-[250] flex items-center justify-center bg-black/60 px-4" onMouseDown={(event) => { if (event.target === event.currentTarget) closeForm(); }}>
          <div role="dialog" aria-modal="true" aria-labelledby="inventory-source-title" className="w-full max-w-md rounded-md border border-dock-border bg-dock-sidebar shadow-2xl">
            <div className="flex items-center justify-between border-b border-dock-border px-4 py-3">
              <h2 id="inventory-source-title" className="text-[13px] font-semibold text-dock-text">{editing ? t("inventory.editSource") : t("inventory.addSource")}</h2>
              <button type="button" onClick={closeForm} className="text-dock-text-muted hover:text-dock-text" aria-label={t("inventory.close")}><X size={14} /></button>
            </div>
            <div className="space-y-4 p-4">
              <label className="block text-[11px] text-dock-text-muted">{t("inventory.sourceName")}<input value={sourceName} onChange={(event) => setSourceName(event.target.value)} maxLength={120} className="mt-1 h-9 w-full rounded border border-dock-border bg-dock-bg px-3 text-[12px] text-dock-text outline-none focus:border-dock-accent" /></label>
              <label className="block text-[11px] text-dock-text-muted">{t("inventory.baseUrl")}<input value={baseUrl} onChange={(event) => setBaseUrl(event.target.value)} placeholder="https://netbox.example.com/" dir="ltr" className="mt-1 h-9 w-full rounded border border-dock-border bg-dock-bg px-3 text-[12px] text-dock-text outline-none focus:border-dock-accent" /></label>
              <label className="block text-[11px] text-dock-text-muted">{t("inventory.apiToken")}<input type="password" value={token} onChange={(event) => setToken(event.target.value)} autoComplete="off" placeholder={editing ? t("inventory.keepToken") : ""} className="mt-1 h-9 w-full rounded border border-dock-border bg-dock-bg px-3 text-[12px] text-dock-text outline-none focus:border-dock-accent" /><span className="mt-1 block text-[9px]">{t("inventory.tokenVaultHint")}</span></label>
            </div>
            <div className="flex justify-end gap-2 border-t border-dock-border px-4 py-3">
              <button type="button" onClick={closeForm} className="rounded px-3 py-2 text-[11px] text-dock-text-muted hover:bg-dock-surface">{t("inventory.cancel")}</button>
              <button type="button" onClick={() => void saveSource()} disabled={saving || !sourceName.trim() || !baseUrl.trim() || (!editing && !token)} className="rounded bg-dock-accent px-3 py-2 text-[11px] font-medium text-white hover:bg-dock-accent-hover disabled:opacity-50">{saving ? t("inventory.saving") : t("inventory.save")}</button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
