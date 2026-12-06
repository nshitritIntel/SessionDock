import { useDeferredValue, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Check, Circle, Pin, Plus, Search, Trash2 } from "lucide-react";
import {
  createDeviceNote,
  deleteDeviceNote,
  getDeviceNotes,
  searchDeviceNotes,
  updateDeviceNote,
  type DeviceNote,
  type DeviceNotePriority,
} from "../../api/commands";
import { useSessionStore } from "../../stores/sessionStore";
import { useToastStore } from "../../stores/toastStore";
import { NotePriorityBadge } from "../NotePriorityBadge";

const priorities: DeviceNotePriority[] = ["low", "normal", "high", "critical"];

export function NotesView() {
  const { t } = useTranslation();
  const sessions = useSessionStore((state) => state.sessions);
  const addToast = useToastStore((state) => state.addToast);
  const [notes, setNotes] = useState<DeviceNote[]>([]);
  const [sessionFilter, setSessionFilter] = useState("");
  const [query, setQuery] = useState("");
  const deferredQuery = useDeferredValue(query.trim());
  const [draftSessionId, setDraftSessionId] = useState("");
  const [content, setContent] = useState("");
  const [priority, setPriority] = useState<DeviceNotePriority>("normal");
  const [dueDate, setDueDate] = useState("");
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!draftSessionId && sessions[0]) setDraftSessionId(sessions[0].id);
  }, [draftSessionId, sessions]);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    const request = deferredQuery
      ? searchDeviceNotes(deferredQuery, sessionFilter || undefined)
      : getDeviceNotes(sessionFilter || undefined);
    void request
      .then((result) => { if (!cancelled) setNotes(result); })
      .catch((error) => { if (!cancelled) addToast("error", `${t("notes.loadFailed")}: ${String(error)}`); })
      .finally(() => { if (!cancelled) setLoading(false); });
    return () => { cancelled = true; };
  }, [addToast, deferredQuery, sessionFilter, t]);

  const replaceNote = (note: DeviceNote) => {
    setNotes((current) => current.map((item) => item.id === note.id ? note : item));
  };

  const handleCreate = async () => {
    if (!draftSessionId || !content.trim()) return;
    setSaving(true);
    try {
      const created = await createDeviceNote({
        sessionId: draftSessionId,
        content,
        priority,
        dueDate: dueDate || undefined,
      });
      setContent("");
      setDueDate("");
      if (!sessionFilter || sessionFilter === created.sessionId) {
        setNotes((current) => [created, ...current]);
      }
      addToast("success", t("notes.created"));
    } catch (error) {
      addToast("error", `${t("notes.createFailed")}: ${String(error)}`);
    } finally {
      setSaving(false);
    }
  };

  const handleUpdate = async (id: string, patch: Parameters<typeof updateDeviceNote>[0]) => {
    try {
      replaceNote(await updateDeviceNote({ ...patch, id }));
    } catch (error) {
      addToast("error", `${t("notes.updateFailed")}: ${String(error)}`);
    }
  };

  const handleDelete = async (id: string) => {
    if (!window.confirm(t("notes.deleteConfirm"))) return;
    try {
      await deleteDeviceNote(id);
      setNotes((current) => current.filter((note) => note.id !== id));
    } catch (error) {
      addToast("error", `${t("notes.deleteFailed")}: ${String(error)}`);
    }
  };

  const sessionById = new Map(sessions.map((session) => [session.id, session]));
  const deviceOptions = sessions.map(session => <option key={session.id} value={session.id}>{session.name}{session.inventory_source_id ? ` · NetBox${session.host ? ` · ${session.host}` : ""}` : ""}</option>);

  return (
    <div className="flex h-full flex-col overflow-hidden bg-dock-bg">
      <header className="flex flex-wrap items-center gap-3 border-b border-dock-border px-6 py-4">
        <div className="min-w-48 flex-1">
          <h1 className="text-[15px] font-semibold text-dock-text">{t("notes.title")}</h1>
          <p className="mt-0.5 text-[11px] text-dock-text-muted">{t("notes.summary", { count: notes.length })}</p>
        </div>
        <label className="relative min-w-56 flex-1 max-w-sm">
          <Search className="pointer-events-none absolute start-3 top-2.5 text-dock-text-muted" size={13} />
          <input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            maxLength={200}
            placeholder={t("notes.search")}
            aria-label={t("notes.search")}
            className="h-8 w-full rounded-md border border-dock-border bg-dock-sidebar ps-9 pe-3 text-[12px] text-dock-text outline-none focus:border-dock-accent"
          />
        </label>
        <select
          value={sessionFilter}
          onChange={(event) => setSessionFilter(event.target.value)}
          aria-label={t("notes.filterSession")}
          className="h-8 min-w-48 rounded-md border border-dock-border bg-dock-sidebar px-2 text-[12px] text-dock-text outline-none focus:border-dock-accent"
        >
          <option value="">{t("notes.allDevices")}</option>
          {deviceOptions}
        </select>
      </header>

      <section className="grid gap-3 border-b border-dock-border bg-dock-sidebar/40 px-6 py-4 lg:grid-cols-[minmax(12rem,0.7fr)_minmax(18rem,2fr)_9rem_10rem_auto]">
        <select
          value={draftSessionId}
          onChange={(event) => setDraftSessionId(event.target.value)}
          aria-label={t("notes.device")}
          className="h-9 rounded-md border border-dock-border bg-dock-sidebar px-2 text-[12px] text-dock-text outline-none focus:border-dock-accent"
        >
          <option value="" disabled>{t("notes.selectDevice")}</option>
          {deviceOptions}
        </select>
        <textarea
          value={content}
          onChange={(event) => setContent(event.target.value)}
          maxLength={10_000}
          rows={2}
          placeholder={t("notes.contentPlaceholder")}
          aria-label={t("notes.content")}
          className="min-h-9 resize-y rounded-md border border-dock-border bg-dock-sidebar px-3 py-2 text-[12px] text-dock-text outline-none focus:border-dock-accent"
        />
        <select
          value={priority}
          onChange={(event) => setPriority(event.target.value as DeviceNotePriority)}
          aria-label={t("notes.priority")}
          className="h-9 rounded-md border border-dock-border bg-dock-sidebar px-2 text-[12px] text-dock-text outline-none focus:border-dock-accent"
        >
          {priorities.map((value) => <option key={value} value={value}>{t(`notes.priorities.${value}`)}</option>)}
        </select>
        <input
          type="date"
          value={dueDate}
          onChange={(event) => setDueDate(event.target.value)}
          aria-label={t("notes.dueDate")}
          className="h-9 rounded-md border border-dock-border bg-dock-sidebar px-2 text-[12px] text-dock-text outline-none focus:border-dock-accent"
        />
        <button
          type="button"
          onClick={() => void handleCreate()}
          disabled={saving || !draftSessionId || !content.trim()}
          className="flex h-9 items-center justify-center gap-1.5 rounded-md bg-dock-accent px-3 text-[12px] font-medium text-white hover:bg-dock-accent-hover disabled:cursor-not-allowed disabled:opacity-50"
        >
          <Plus size={13} /> {saving ? t("notes.saving") : t("notes.add")}
        </button>
      </section>

      <div className="flex-1 overflow-y-auto px-6 py-4">
        {loading ? (
          <p className="py-10 text-center text-[12px] text-dock-text-muted">{t("notes.loading")}</p>
        ) : notes.length === 0 ? (
          <p className="py-10 text-center text-[12px] text-dock-text-muted">{t("notes.empty")}</p>
        ) : (
          <div className="mx-auto max-w-5xl divide-y divide-dock-border border-y border-dock-border">
            {notes.map((note) => {
              const session = sessionById.get(note.sessionId);
              return (
                <article key={note.id} className={`flex gap-3 px-2 py-3 ${note.completed ? "opacity-60" : ""}`}>
                  <button
                    type="button"
                    onClick={() => void handleUpdate(note.id, { id: note.id, completed: !note.completed })}
                    title={note.completed ? t("notes.markOpen") : t("notes.markComplete")}
                    aria-label={note.completed ? t("notes.markOpen") : t("notes.markComplete")}
                    className="mt-0.5 text-dock-text-muted hover:text-dock-accent"
                  >
                    {note.completed ? <Check size={16} /> : <Circle size={16} />}
                  </button>
                  <div className="min-w-0 flex-1">
                    <div className="mb-1 flex flex-wrap items-center gap-2 text-[10px] text-dock-text-muted">
                      <span className="font-medium text-dock-text">{session?.name ?? t("notes.unknownDevice")}</span>
                      {session?.host && <span dir="ltr">{session.host}</span>}
                      <NotePriorityBadge priority={note.priority} />
                      {note.dueDate && <span>{t("notes.due", { date: note.dueDate })}</span>}
                    </div>
                    <p className={`whitespace-pre-wrap break-words text-[12px] text-dock-text ${note.completed ? "line-through" : ""}`}>{note.content}</p>
                  </div>
                  <button
                    type="button"
                    onClick={() => void handleUpdate(note.id, { id: note.id, pinned: !note.pinned })}
                    title={note.pinned ? t("notes.unpin") : t("notes.pin")}
                    aria-label={note.pinned ? t("notes.unpin") : t("notes.pin")}
                    className={note.pinned ? "text-dock-accent" : "text-dock-text-muted hover:text-dock-text"}
                  >
                    <Pin size={14} fill={note.pinned ? "currentColor" : "none"} />
                  </button>
                  <button
                    type="button"
                    onClick={() => void handleDelete(note.id)}
                    title={t("notes.delete")}
                    aria-label={t("notes.delete")}
                    className="text-dock-text-muted hover:text-red-400"
                  >
                    <Trash2 size={14} />
                  </button>
                </article>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
