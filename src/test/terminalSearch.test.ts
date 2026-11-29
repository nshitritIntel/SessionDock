import { describe, expect, it, vi } from "vitest";
import {
  findTerminalMatch,
  formatTerminalSearchResults,
  TERMINAL_SEARCH_OPTIONS,
} from "../utils/terminalSearch";

describe("terminal search", () => {
  it("formats current and total match counts", () => {
    expect(formatTerminalSearchResults(-1, 0)).toBe("0 / 0");
    expect(formatTerminalSearchResults(0, 15)).toBe("1 / 15");
    expect(formatTerminalSearchResults(4, 15)).toBe("5 / 15");
  });

  it("navigates next and previous with visible match decorations", () => {
    const addon = {
      findNext: vi.fn(() => true),
      findPrevious: vi.fn(() => true),
    };

    expect(findTerminalMatch(addon, "interface", "next")).toBe(true);
    expect(addon.findNext).toHaveBeenCalledWith("interface", TERMINAL_SEARCH_OPTIONS);
    expect(findTerminalMatch(addon, "interface", "previous")).toBe(true);
    expect(addon.findPrevious).toHaveBeenCalledWith("interface", TERMINAL_SEARCH_OPTIONS);
  });

  it("does not search an empty query", () => {
    const addon = { findNext: vi.fn(() => true), findPrevious: vi.fn(() => true) };
    expect(findTerminalMatch(addon, "", "next")).toBe(false);
    expect(addon.findNext).not.toHaveBeenCalled();
  });
});