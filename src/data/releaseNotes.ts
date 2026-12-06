import type { AppEdition } from "../config/edition";

export interface BundledReleaseNote {
  id: string;
  versionPrefix: string;
  edition: AppEdition | "all";
  publishedAt: string;
  sections: Array<{
    titleKey: string;
    itemKeys: string[];
  }>;
}

export const bundledReleaseNotes: BundledReleaseNote[] = [
  {
    id: "2.1.3",
    versionPrefix: "2.1.3",
    edition: "stable",
    publishedAt: "2026-12-06",
    sections: [
      { titleKey: "releaseNotes.sections.new", itemKeys: [
        "releaseNotes.entries.dev213.quickConnect", "releaseNotes.entries.dev213.deviceNotes",
        "releaseNotes.entries.stable213.inventory", "releaseNotes.entries.stable213.targets",
        "releaseNotes.entries.stable213.center",
      ] },
      { titleKey: "releaseNotes.sections.fixed", itemKeys: [
        "releaseNotes.entries.dev213.paste", "releaseNotes.entries.dev213.sshResolution",
        "releaseNotes.entries.stable213.recent",
      ] },
    ],
  },
  {
    id: "2.1.3-dev",
    versionPrefix: "2.1.3-dev",
    edition: "dev",
    publishedAt: "2026-07-12",
    sections: [
      {
        titleKey: "releaseNotes.sections.fixed",
        itemKeys: [
          "releaseNotes.entries.dev213.paste",
          "releaseNotes.entries.dev213.sshResolution",
        ],
      },
      {
        titleKey: "releaseNotes.sections.new",
        itemKeys: [
          "releaseNotes.entries.dev213.quickConnect",
          "releaseNotes.entries.dev213.netbox",
          "releaseNotes.entries.dev213.deviceNotes",
        ],
      },
    ],
  },
  {
    id: "2.1.2",
    versionPrefix: "2.1.2",
    edition: "stable",
    publishedAt: "2026-06-01",
    sections: [
      {
        titleKey: "releaseNotes.sections.new",
        itemKeys: ["releaseNotes.entries.stable212.workspace"],
      },
    ],
  },
];

export function releaseNoteForVersion(
  version: string | null,
  edition: AppEdition,
): BundledReleaseNote | undefined {
  if (!version) return undefined;
  return bundledReleaseNotes.find(
    (release) =>
      (release.edition === "all" || release.edition === edition)
      && (version === release.versionPrefix || (edition === "dev" && version.startsWith(`${release.versionPrefix}.`))),
  );
}

export function releaseReadToken(release: BundledReleaseNote, version: string): string {
  return `${release.id}:${version}`;
}

export function isReleaseUnread(
  release: BundledReleaseNote | undefined,
  version: string | null,
  readToken: string | null,
): boolean {
  return Boolean(release && version && releaseReadToken(release, version) !== readToken);
}
