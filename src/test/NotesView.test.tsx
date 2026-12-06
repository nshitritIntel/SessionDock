import { render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NotesView } from "../components/views/NotesView";
import { useSessionStore } from "../stores/sessionStore";
import type { Session } from "../types";

const noteApi = vi.hoisted(() => ({
  getDeviceNotes: vi.fn(),
  searchDeviceNotes: vi.fn(),
  createDeviceNote: vi.fn(),
  updateDeviceNote: vi.fn(),
  deleteDeviceNote: vi.fn(),
}));

const i18nMock = vi.hoisted(() => ({ t: (key: string) => key }));

vi.mock("react-i18next", () => ({
  useTranslation: () => i18nMock,
}));

vi.mock("../api/commands", async (importOriginal) => ({
  ...await importOriginal<typeof import("../api/commands")>(),
  ...noteApi,
}));

const session: Session = {
  id: "9ca677ba-9495-48f2-a78d-5ab32239f879",
  name: "Core switch",
  host: "switch.example.test",
  port: 22,
  protocol: "ssh",
  authentication_method: "password",
  jump_host_ids: [],
  favorite: false,
  connection_timeout: 30,
  keepalive_interval: 60,
  connection_count: 0,
  created_at: "2026-07-01T00:00:00Z",
  updated_at: "2026-07-01T00:00:00Z",
  bmc_use_https: true,
  bmc_viewer_mode: "web",
  bmc_ignore_tls_errors: false,
  bmc_open_console_automatically: false,
  bmc_open_fullscreen: false,
  bmc_timeout_seconds: 30,
  bmc_redfish_enabled: true,
  bmc_cookie_persistence: "application",
  serial_baud_rate: 9600,
  reconnect_mode: "disabled",
};

describe("device notes view", () => {
  afterEach(() => {
    vi.clearAllMocks();
    useSessionStore.setState({ sessions: [] });
  });

  it("renders markup-like note content as plain text", async () => {
    noteApi.getDeviceNotes.mockResolvedValue([{
      id: "f6112e25-e63e-4be2-9d8f-ab5f813e999a",
      sessionId: session.id,
      content: "<img src=x onerror=alert(1)>",
      completed: false,
      pinned: false,
      priority: "normal",
      createdAt: "2026-07-01T00:00:00Z",
      updatedAt: "2026-07-01T00:00:00Z",
    }]);
    useSessionStore.setState({ sessions: [session] });

    const { container } = render(<NotesView />);

    await waitFor(() => expect(screen.getByText("<img src=x onerror=alert(1)>")).toBeInTheDocument());
    expect(container.querySelector("img")).toBeNull();
    expect(screen.getAllByText("Core switch").length).toBeGreaterThanOrEqual(2);
  });
});
