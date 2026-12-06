import { describe, expect, it } from "vitest";
import { isReleaseUnread, releaseNoteForVersion, releaseReadToken } from "../data/releaseNotes";
import { storageKeyFor } from "../config/edition";
import en from "../locales/en.json";
import he from "../locales/he.json";

describe("bundled release notes", () => {
  it("announces NetBox Inventory in both Dev locales", () => {
    expect(releaseNoteForVersion("2.1.3-dev.28", "dev")?.sections.flatMap(section => section.itemKeys)).toContain("releaseNotes.entries.dev213.netbox");
    for (const locale of [en, he]) expect(locale.releaseNotes.entries.dev213).toHaveProperty("netbox", expect.stringContaining("NetBox"));
  });
  it("selects only the installed version and edition", () => {
    expect(releaseNoteForVersion("2.1.3-dev.17", "dev")?.id).toBe("2.1.3-dev");
    expect(releaseNoteForVersion("2.1.3-dev.17", "stable")).toBeUndefined();
    expect(releaseNoteForVersion("2.1.2", "stable")?.id).toBe("2.1.2");
    expect(releaseNoteForVersion(null, "dev")).toBeUndefined();
  });

  it("reports unread state only until the selected release is read", () => {
    const release = releaseNoteForVersion("2.1.3-dev.17", "dev");
    expect(isReleaseUnread(release, "2.1.3-dev.17", null)).toBe(true);
    expect(isReleaseUnread(release, "2.1.3-dev.17", "2.1.3-dev:2.1.3-dev.16")).toBe(true);
    expect(isReleaseUnread(release, "2.1.3-dev.17", releaseReadToken(release!, "2.1.3-dev.17"))).toBe(false);
  });

  it("isolates stable and development read markers", () => {
    expect(storageKeyFor("sessiondock-release-notes-read", "stable")).toBe("sessiondock-release-notes-read");
    expect(storageKeyFor("sessiondock-release-notes-read", "dev")).toBe("sessiondock-release-notes-read-dev");
  });
});
