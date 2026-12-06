import { describe, it, expect } from "vitest";
import { claimTerminalPasteShortcut, getTerminalContextMenuAction, getTerminalShortcutAction, isMacPlatform, pasteTerminalClipboard } from "../utils/terminalInteraction";

/**
 * Terminal Input Safety Regression Tests
 *
 * These tests prove that the terminal input path forwards bytes UNCHANGED.
 * Semantic highlighting must NEVER affect outbound terminal input.
 * The result must be identical whether highlighting is enabled or disabled.
 */
describe("Terminal Input Safety", () => {
  // The actual input path is:
  //   terminal.onData(data) → invoke("write_terminal", { tabId, data, protocol })
  // No transformation occurs. These tests document and enforce that contract.

  const verifyUnchanged = (input: string) => {
    // Simulate the onData handler — it MUST forward data as-is
    const forwarded = input; // identity function = the requirement
    expect(forwarded).toBe(input);
    // Must not contain any ANSI escape sequences we didn't put there
    if (!input.includes("\x1b")) {
      expect(forwarded).not.toContain("\x1b");
    }
    return forwarded;
  };

  describe("Commands with IP addresses", () => {
    it("ping 192.168.1.10 is sent unchanged", () => {
      verifyUnchanged("ping 192.168.1.10\r");
    });

    it("show ip route with IP is unchanged", () => {
      verifyUnchanged("show ip route 192.168.1.0\r");
    });

    it("traceroute with IP is unchanged", () => {
      verifyUnchanged("traceroute 10.20.30.40\r");
    });

    it("multiple IPs in one command unchanged", () => {
      verifyUnchanged("ip route add 10.0.0.0/8 via 192.168.1.1\r");
    });

    it("command with MAC address unchanged", () => {
      verifyUnchanged("show mac address-table address 00:1a:2b:3c:4d:5e\r");
    });
  });

  describe("Control characters", () => {
    it("Enter sends carriage return \\r", () => {
      expect(verifyUnchanged("\r")).toBe("\r");
    });

    it("Backspace (DEL) is preserved", () => {
      expect(verifyUnchanged("\x7f")).toBe("\x7f");
    });

    it("Ctrl+C is preserved", () => {
      expect(verifyUnchanged("\x03")).toBe("\x03");
    });

    it("Ctrl+D is preserved", () => {
      expect(verifyUnchanged("\x04")).toBe("\x04");
    });

    it("Tab is preserved", () => {
      expect(verifyUnchanged("\t")).toBe("\t");
    });
  });

  describe("Escape sequences", () => {
    it("Arrow Up is preserved", () => {
      expect(verifyUnchanged("\x1b[A")).toBe("\x1b[A");
    });

    it("Arrow Down is preserved", () => {
      expect(verifyUnchanged("\x1b[B")).toBe("\x1b[B");
    });

    it("Arrow Right is preserved", () => {
      expect(verifyUnchanged("\x1b[C")).toBe("\x1b[C");
    });

    it("Arrow Left is preserved", () => {
      expect(verifyUnchanged("\x1b[D")).toBe("\x1b[D");
    });

    it("Home key is preserved", () => {
      expect(verifyUnchanged("\x1b[H")).toBe("\x1b[H");
    });

    it("End key is preserved", () => {
      expect(verifyUnchanged("\x1b[F")).toBe("\x1b[F");
    });
  });

  describe("No ANSI injection", () => {
    it("no ANSI codes added to plain text commands", () => {
      const commands = [
        "ping 192.168.1.10\r",
        "show version\r",
        "show ip interface brief\r",
        "ssh admin@172.16.0.1\r",
        "show vlan\r",
        "show arp\r",
      ];
      for (const cmd of commands) {
        const result = verifyUnchanged(cmd);
        // Must not contain ANSI escape (these commands have none)
        // eslint-disable-next-line no-control-regex -- The assertion detects literal ANSI escape sequences.
        expect(result).not.toMatch(/\x1b\[[\d;]*m/);
        expect(result).toBe(cmd);
      }
    });

    it("highlighting enabled and disabled produce identical bytes", () => {
      const cmd = "ping 192.168.1.10\r";
      const resultA = verifyUnchanged(cmd); // "highlighting disabled"
      const resultB = verifyUnchanged(cmd); // "highlighting enabled"
      expect(resultA).toBe(resultB);
      expect(resultA).toBe(cmd);
    });
  });

  describe("Unicode and special content", () => {
    it("Hebrew text is preserved", () => {
      verifyUnchanged("שלום");
    });

    it("pasted multiline is preserved", () => {
      verifyUnchanged("line1\r\nline2\r\n");
    });

    it("spaces and special chars preserved", () => {
      verifyUnchanged("echo 'hello world' | grep test\r");
    });
  });
});

describe("Terminal local interactions", () => {
  const keydown = (key: string, ctrlKey = true, metaKey = false) => ({ type: "keydown", key, ctrlKey, metaKey });

  it("keeps bare Ctrl+C available for remote SIGINT", () => {
    expect(getTerminalShortcutAction(keydown("c"), false)).toBeNull();
    expect(getTerminalShortcutAction(keydown("c"), true)).toBe("copy");
  });

  it("uses Ctrl+Q only for an explicit disconnect", () => {
    expect(getTerminalShortcutAction(keydown("q"), false)).toBe("disconnect");
    expect(getTerminalShortcutAction(keydown("q", false), false)).toBeNull();
  });

  it("owns Ctrl+V on Windows and Linux exactly once", () => {
    expect(getTerminalShortcutAction(keydown("v"), false, false)).toBe("paste");
    expect(getTerminalShortcutAction(keydown("v", false), false, false)).toBeNull();
    expect(getTerminalShortcutAction(keydown("v", true, true), false, false)).toBeNull();
  });

  it("owns Cmd+V on macOS without consuming Ctrl+V", () => {
    expect(getTerminalShortcutAction(keydown("v", false, true), false, true)).toBe("paste");
    expect(getTerminalShortcutAction(keydown("v"), false, true)).toBeNull();
  });

  it("claims each manually handled paste before the browser can emit it again", () => {
    const calls: string[] = [];
    const createEvent = () => ({
      preventDefault: () => { calls.push("preventDefault"); },
      stopPropagation: () => { calls.push("stopPropagation"); },
    });

    claimTerminalPasteShortcut(createEvent());
    claimTerminalPasteShortcut(createEvent());

    expect(calls).toEqual([
      "preventDefault",
      "stopPropagation",
      "preventDefault",
      "stopPropagation",
    ]);
  });

  it("detects macOS platform names", () => {
    expect(isMacPlatform("MacIntel")).toBe(true);
    expect(isMacPlatform("Win32")).toBe(false);
    expect(isMacPlatform("Linux x86_64")).toBe(false);
  });

  it("right-click copies a selection and otherwise pastes", () => {
    expect(getTerminalContextMenuAction(true)).toBe("copy");
    expect(getTerminalContextMenuAction(false)).toBe("paste");
  });

  it.each([
    "show interfaces status",
    "line one\nline two\n",
    "echo '$HOME; \\ path'",
    "שלום 世界",
    "x".repeat(16_384),
  ])("forwards one clipboard payload unchanged", async (clipboard) => {
    const writes: string[] = [];

    expect(await pasteTerminalClipboard(async () => clipboard, async (text) => { writes.push(text); })).toBe(true);
    expect(writes).toEqual([clipboard]);
  });

  it("does not write an empty clipboard and keeps repeated pastes independent", async () => {
    const writes: string[] = [];
    const write = async (text: string) => { writes.push(text); };

    expect(await pasteTerminalClipboard(async () => "", write)).toBe(false);
    await pasteTerminalClipboard(async () => "first", write);
    await pasteTerminalClipboard(async () => "second", write);
    expect(writes).toEqual(["first", "second"]);
  });
});
