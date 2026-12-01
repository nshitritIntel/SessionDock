export type AppEdition = "stable" | "dev";

export function parseAppEdition(value: unknown): AppEdition {
  return value === "dev" ? "dev" : "stable";
}

export function storageKeyFor(baseKey: string, edition: AppEdition): string {
  return edition === "dev" ? `${baseKey}-dev` : baseKey;
}

export const appEdition = parseAppEdition(import.meta.env.VITE_SESSIONDOCK_EDITION);
export const isDevEdition = appEdition === "dev";
export const appDisplayName = isDevEdition ? "SessionDock Dev" : "SessionDock";
export const storageKey = (baseKey: string) => storageKeyFor(baseKey, appEdition);