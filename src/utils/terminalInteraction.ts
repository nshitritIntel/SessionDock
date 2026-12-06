export type TerminalShortcutAction = "search" | "copy" | "paste" | "disconnect";

interface TerminalKeyEvent {
  type: string;
  key: string;
  ctrlKey: boolean;
  metaKey?: boolean;
}

interface ClaimableTerminalKeyEvent {
  preventDefault: () => void;
  stopPropagation: () => void;
}

export function getTerminalShortcutAction(
  event: TerminalKeyEvent,
  hasSelection: boolean,
  isMac = false,
): TerminalShortcutAction | null {
  if (event.type !== "keydown") return null;

  if (event.key.toLowerCase() === "v") {
    return isMac
      ? event.metaKey && !event.ctrlKey ? "paste" : null
      : event.ctrlKey && !event.metaKey ? "paste" : null;
  }

  if (!event.ctrlKey) return null;

  switch (event.key.toLowerCase()) {
    case "f":
      return "search";
    case "c":
      return hasSelection ? "copy" : null;
    case "q":
      return "disconnect";
    default:
      return null;
  }
}

export function getTerminalContextMenuAction(hasSelection: boolean): "copy" | "paste" {
  return hasSelection ? "copy" : "paste";
}

export function isMacPlatform(platform: string): boolean {
  return /mac/i.test(platform);
}

export function claimTerminalPasteShortcut(event: ClaimableTerminalKeyEvent): void {
  event.preventDefault();
  event.stopPropagation();
}

export async function pasteTerminalClipboard(
  readClipboard: () => Promise<string | null>,
  writeTerminal: (text: string) => Promise<void>,
): Promise<boolean> {
  const text = await readClipboard();
  if (!text) return false;
  await writeTerminal(text);
  return true;
}