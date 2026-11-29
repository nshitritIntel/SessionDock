import type { ISearchOptions } from "@xterm/addon-search";

export interface TerminalSearchAddon {
  findNext: (query: string, options?: ISearchOptions) => boolean;
  findPrevious: (query: string, options?: ISearchOptions) => boolean;
}

export const TERMINAL_SEARCH_OPTIONS: ISearchOptions = {
  decorations: {
    matchBackground: "#6B5300",
    matchBorder: "#FACC15",
    matchOverviewRuler: "#FACC15",
    activeMatchBackground: "#854D0E",
    activeMatchBorder: "#FEF08A",
    activeMatchColorOverviewRuler: "#FEF08A",
  },
};

export function findTerminalMatch(
  addon: TerminalSearchAddon | null,
  query: string,
  direction: "next" | "previous",
): boolean {
  if (!addon || !query) return false;
  return direction === "next"
    ? addon.findNext(query, TERMINAL_SEARCH_OPTIONS)
    : addon.findPrevious(query, TERMINAL_SEARCH_OPTIONS);
}

export function formatTerminalSearchResults(resultIndex: number, resultCount: number): string {
  const current = resultIndex >= 0 && resultCount > 0 ? resultIndex + 1 : 0;
  return `${current} / ${resultCount}`;
}