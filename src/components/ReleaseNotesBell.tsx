import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Bell, X } from "lucide-react";
import { appEdition, storageKey } from "../config/edition";
import { useAppVersion } from "../hooks/useAppVersion";
import { isReleaseUnread, releaseNoteForVersion, releaseReadToken } from "../data/releaseNotes";

const readStateKey = storageKey("sessiondock-release-notes-read");

export function ReleaseNotesBell() {
  const { t } = useTranslation();
  const { version } = useAppVersion();
  const release = releaseNoteForVersion(version, appEdition);
  const [open, setOpen] = useState(false);
  const [readToken, setReadToken] = useState(() => localStorage.getItem(readStateKey));
  const unread = isReleaseUnread(release, version, readToken);

  useEffect(() => {
    if (!open || !release || !version) return;
    const token = releaseReadToken(release, version);
    if (readToken === token) return;
    localStorage.setItem(readStateKey, token);
    setReadToken(token);
  }, [open, readToken, release, version]);

  return (
    <div className="relative ms-auto">
      <button
        type="button"
        onClick={() => setOpen((current) => !current)}
        className="relative rounded p-1.5 text-dock-text-muted hover:bg-dock-surface hover:text-dock-text"
        title={t("releaseNotes.title")}
        aria-label={t("releaseNotes.title")}
        aria-expanded={open}
      >
        <Bell size={14} />
        {unread && <span className="absolute end-0.5 top-0.5 h-1.5 w-1.5 rounded-full bg-dock-accent" aria-label={t("releaseNotes.unread")} />}
      </button>

      {open && (
        <div className="fixed start-3 top-12 z-[220] w-80 max-w-[calc(100vw-1.5rem)] overflow-hidden rounded-md border border-dock-border bg-dock-sidebar shadow-2xl">
          <div className="flex items-start gap-3 border-b border-dock-border px-4 py-3">
            <div className="min-w-0 flex-1">
              <h2 className="text-[12px] font-semibold text-dock-text">{t("releaseNotes.title")}</h2>
              {release && <p className="mt-0.5 text-[10px] text-dock-text-muted">v{version} · {release.publishedAt}</p>}
            </div>
            <button type="button" onClick={() => setOpen(false)} className="text-dock-text-muted hover:text-dock-text" aria-label={t("releaseNotes.close")}>
              <X size={14} />
            </button>
          </div>
          <div className="max-h-96 overflow-y-auto px-4 py-3">
            {release ? release.sections.map((section) => (
              <section key={section.titleKey} className="mb-4 last:mb-0">
                <h3 className="mb-1.5 text-[10px] font-semibold uppercase text-dock-text-muted">{t(section.titleKey)}</h3>
                <ul className="space-y-2">
                  {section.itemKeys.map((itemKey) => (
                    <li key={itemKey} className="border-s-2 border-dock-border ps-2 text-[11px] leading-5 text-dock-text">{t(itemKey)}</li>
                  ))}
                </ul>
              </section>
            )) : (
              <p className="py-4 text-center text-[11px] text-dock-text-muted">{t("releaseNotes.none")}</p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
