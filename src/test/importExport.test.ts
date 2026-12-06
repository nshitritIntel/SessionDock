import { beforeEach, describe, it, expect, vi } from "vitest";
import { createCsvExport, importFolderHierarchy, parseCsvImport, parseCsvImportData, createSafeExport, openTextFile, parseJsonImport, saveTextFile } from "../utils/importExport";
import type { Session, Folder } from "../types";

const fileMocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  open: vi.fn(),
  save: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: fileMocks.invoke,
  isTauri: () => true,
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: fileMocks.open, save: fileMocks.save }));

beforeEach(() => {
  vi.clearAllMocks();
});

const mockSession: Session = {
  id: "test-1",
  name: "Core-Switch-01",
  host: "192.168.1.1",
  port: 22,
  protocol: "ssh",
  username: "admin",
  authentication_method: "password",
  jump_host_ids: [],
  favorite: true,
  connection_timeout: 30,
  keepalive_interval: 60,
  connection_count: 5,
  device_type: "Switch",
  vendor: "Cisco",
  model: "C9300",
  description: "Main distribution switch",
  created_at: "2026-01-01T00:00:00Z",
  updated_at: "2026-01-01T00:00:00Z",
  last_connected_at: "2026-07-01T00:00:00Z",
  bmc_use_https: true,
  bmc_viewer_mode: "web",
  bmc_ignore_tls_errors: false,
  bmc_open_console_automatically: false,
  bmc_open_fullscreen: false,
  bmc_timeout_seconds: 30,
  bmc_redfish_enabled: true,
  bmc_cookie_persistence: "application",
  reconnect_mode: "automatic",
};

const mockFolder: Folder = {
  id: "folder-1",
  name: "Data Center",
  sort_order: 0,
  created_at: "2026-01-01T00:00:00Z",
  updated_at: "2026-01-01T00:00:00Z",
};

describe("CSV Export", () => {
  it("creates valid CSV with headers", () => {
    const csv = createCsvExport([mockSession]);
    const lines = csv.split("\n");
    expect(lines[0]).toContain("Name");
    expect(lines[0]).toContain("Host");
    expect(lines[0]).toContain("Protocol");
    expect(lines.length).toBe(2);
  });

  it("does not include passwords", () => {
    const csv = createCsvExport([mockSession]);
    expect(csv.toLowerCase()).not.toContain("password");
    // Should not have credential_profile_id or vault references
    expect(csv).not.toContain("credential_profile_id");
  });

  it("escapes commas in values", () => {
    const session = { ...mockSession, description: "Has, comma" };
    const csv = createCsvExport([session]);
    expect(csv).toContain('"Has, comma"');
  });

  it("omits a BMC console URL containing a ticket", () => {
    const bmc = { ...mockSession, protocol: "bmc" as const, bmc_console_url: "https://bmc.lab/console?ticket=secret" };
    expect(createCsvExport([bmc])).not.toContain("secret");
    expect(createSafeExport([bmc], [], new Map()).sessions[0].bmc_console_url).toBeUndefined();
  });
});

describe("CSV Import", () => {
  it("parses CSV correctly", () => {
    const csv = "Name,Host,Port,Protocol,Username\nSwitch-01,10.0.0.1,22,ssh,admin";
    const sessions = parseCsvImport(csv);
    expect(sessions).toHaveLength(1);
    expect(sessions[0].name).toBe("Switch-01");
    expect(sessions[0].host).toBe("10.0.0.1");
    expect(sessions[0].port).toBe(22);
    expect(sessions[0].protocol).toBe("ssh");
  });

  it("handles empty CSV", () => {
    expect(parseCsvImport("")).toHaveLength(0);
    expect(parseCsvImport("Name,Host\n")).toHaveLength(0);
  });

  it("handles quoted fields", () => {
    const csv = 'Name,Host,Description\n"Switch, Main","10.0.0.1","A ""special"" device"';
    const sessions = parseCsvImport(csv);
    expect(sessions[0].name).toBe("Switch, Main");
    expect(sessions[0].description).toBe('A "special" device');
  });

  it("round-trips nested folders and session placement", () => {
    const childFolder: Folder = {
      ...mockFolder,
      id: "folder-2",
      name: "Switches",
      parent_id: mockFolder.id,
      sort_order: 1,
    };
    const csv = createCsvExport(
      [{ ...mockSession, folder_id: childFolder.id }],
      [mockFolder, childFolder],
    );

    const imported = parseCsvImportData(csv);
    expect(imported.folders).toEqual([
      { id: "folder-1", name: "Data Center", parent_id: undefined, sort_order: 0 },
      { id: "folder-2", name: "Switches", parent_id: "folder-1", sort_order: 1 },
    ]);
    expect(imported.sessions[0].folder_id).toBe("folder-2");
    expect(imported.sessions[0].reconnect_mode).toBe("automatic");
  });

  it("rejects unknown reconnect modes from CSV", () => {
    const sessions = parseCsvImport("Name,Host,Reconnect Mode\nSwitch,10.0.0.1,unsafe");
    expect(sessions[0].reconnect_mode).toBeUndefined();
  });

  it("remaps parent and session folder IDs during import", async () => {
    const created: Array<{ name: string; parent_id?: string }> = [];
    const idMap = await importFolderHierarchy(
      [
        { id: "old-root", name: "Data Center", sort_order: 0 },
        { id: "old-child", name: "Switches", parent_id: "old-root", sort_order: 0 },
      ],
      async (folder) => {
        created.push(folder);
        return {
          id: `new-${created.length}`,
          ...folder,
          sort_order: 0,
          created_at: "2026-01-01T00:00:00Z",
          updated_at: "2026-01-01T00:00:00Z",
        };
      },
    );

    expect(created).toEqual([
      { name: "Data Center", parent_id: undefined },
      { name: "Switches", parent_id: "new-1" },
    ]);
    expect(idMap.get("old-child")).toBe("new-2");
  });
});

describe("JSON Export", () => {
  it("creates safe export without credentials", () => {
    const tags = new Map<string, string[]>();
    tags.set("test-1", ["production", "datacenter"]);

    const exported = createSafeExport([mockSession], [mockFolder], tags);

    expect(exported.version).toBe("1.0");
    expect(exported.application).toBe("SessionDock");
    expect(exported.contains_credentials).toBe(false);
    expect(exported.sessions).toHaveLength(1);
    expect(exported.folders).toHaveLength(1);
    expect(exported.tags).toContain("production");
    expect(exported.sessions[0].reconnect_mode).toBe("automatic");
  });

  it("excludes IDs from exported sessions", () => {
    const tags = new Map<string, string[]>();
    const exported = createSafeExport([mockSession], [], tags);
    const session = exported.sessions[0];
    // The exported session should not have an 'id' field
    expect("id" in session).toBe(false);
  });

  it("excludes credential_profile_id", () => {
    const sessionWithCred = { ...mockSession, credential_profile_id: "cred-123" };
    const tags = new Map<string, string[]>();
    const exported = createSafeExport([sessionWithCred], [], tags);
    expect(JSON.stringify(exported)).not.toContain("cred-123");
  });

  it("exports device notes through non-secret session references", () => {
    const exported = createSafeExport([mockSession], [], new Map(), [{
      id: "note-1",
      sessionId: mockSession.id,
      content: "Replace the failed fan",
      completed: false,
      pinned: true,
      priority: "high",
      dueDate: "2026-07-12",
      createdAt: "2026-07-01T00:00:00Z",
      updatedAt: "2026-07-01T00:00:00Z",
    }]);

    expect(exported.sessions[0].source_ref).toBe(mockSession.id);
    expect(exported.device_notes).toEqual([{
      session_ref: mockSession.id,
      content: "Replace the failed fan",
      completed: false,
      pinned: true,
      priority: "high",
      due_date: "2026-07-12",
    }]);
    expect(JSON.stringify(exported)).not.toContain("credential_profile_id");
  });
});

describe("JSON Import", () => {
  it("parses valid SessionDock export", () => {
    const data = {
      version: "1.0",
      application: "SessionDock",
      exported_at: "2026-01-01",
      contains_credentials: false,
      sessions: [],
      folders: [],
      tags: [],
    };
    const result = parseJsonImport(JSON.stringify(data));
    expect(result).not.toBeNull();
    expect(result?.application).toBe("SessionDock");
    expect(result?.device_notes).toBeUndefined();
  });

  it("rejects invalid JSON", () => {
    expect(parseJsonImport("not json")).toBeNull();
    expect(parseJsonImport('{"foo": "bar"}')).toBeNull();
  });

  it("validates all device notes and their references before accepting an import", () => {
    const data = { application: "SessionDock", version: "1.0", sessions: [{ source_ref: "router" }] };
    const note = { session_ref: "router", content: "Check link", completed: false, pinned: true, priority: "normal" };
    const parse = (device_notes: unknown) => parseJsonImport(JSON.stringify({ ...data, device_notes }));
    expect(parse([note, { ...note, due_date: "2028-02-29" }])).not.toBeNull();
    expect(parse([{ ...note, content: "\uFEFF", due_date: "\u00852028-02-29\u0085" }])).not.toBeNull();
    expect(parse([{ ...note, content: "\uD83D\uDCDD".repeat(10000) }])).not.toBeNull();
    for (const invalid of [{}, null, [null], [note, { ...note, session_ref: "missing" }],
      [{ ...note, content: " " }], [{ ...note, content: "x".repeat(10001) }], [{ ...note, pinned: 1 }],
      [{ ...note, completed: "false" }], [{ ...note, priority: "urgent" }], [{ ...note, due_date: 1 }],
      [{ ...note, content: "\u0085" }], [{ ...note, content: "\uFEFF" + "x".repeat(10000) }],
      [{ ...note, content: "\uD800" }], [{ ...note, content: "\uDC00" }],
      [{ ...note, due_date: "\uFEFF2028-02-29" }], [{ ...note, due_date: "2026-02-29" }]]) expect(parse(invalid)).toBeNull();
    expect(parseJsonImport(JSON.stringify({ ...data, sessions: [...data.sessions, ...data.sessions], device_notes: [note] }))).toBeNull();
  });
});

describe("Native file dialogs", () => {
  it("writes the selected save path through the native command", async () => {
    fileMocks.save.mockResolvedValue("C:\\Exports\\sessions.json");
    fileMocks.invoke.mockResolvedValue(undefined);

    await expect(saveTextFile("export data", "sessions.json", "JSON", ["json"]))
      .resolves.toBe("C:\\Exports\\sessions.json");
    expect(fileMocks.invoke).toHaveBeenCalledWith("write_text_file_to_path", {
      path: "C:\\Exports\\sessions.json",
      content: "export data",
    });
  });

  it("reads the selected open path through the native command", async () => {
    fileMocks.open.mockResolvedValue("C:\\Exports\\sessions.json");
    fileMocks.invoke.mockResolvedValue("import data");

    await expect(openTextFile("JSON", ["json"])).resolves.toEqual({
      path: "C:\\Exports\\sessions.json",
      content: "import data",
    });
    expect(fileMocks.invoke).toHaveBeenCalledWith("read_text_file_from_path", {
      path: "C:\\Exports\\sessions.json",
    });
  });
});
