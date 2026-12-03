import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { DevUpdaterSettings } from "../components/settings/DevUpdaterSettings";
import { useAppStore, type TerminalTab } from "../stores/appStore";

const updaterMocks = vi.hoisted(() => ({
  getStatus: vi.fn(),
  configureToken: vi.fn(),
  deleteToken: vi.fn(),
  checkUpdate: vi.fn(),
  installUpdate: vi.fn(),
}));

const addToast = vi.hoisted(() => vi.fn());

vi.mock("../api/commands", () => ({
  getDevUpdaterStatus: updaterMocks.getStatus,
  configureDevUpdaterToken: updaterMocks.configureToken,
  deleteDevUpdaterToken: updaterMocks.deleteToken,
  checkDevUpdate: updaterMocks.checkUpdate,
  installDevUpdate: updaterMocks.installUpdate,
}));

vi.mock("../stores/toastStore", () => ({
  useToastStore: (selector: (state: { addToast: typeof addToast }) => unknown) =>
    selector({ addToast }),
}));

const configuredStatus = {
  enabled: true,
  publicKeyConfigured: true,
  tokenConfigured: true,
  repository: "nshitritIntel/SessionDock-Dev-Releases",
};

const connectedTab: TerminalTab = {
  id: "tab-1",
  sessionId: "session-1",
  sessionName: "Core switch",
  host: "switch.example.test",
  protocol: "ssh",
  status: "connected",
  pinned: false,
};

describe("private Dev updater settings", () => {
  beforeEach(() => {
    updaterMocks.getStatus.mockResolvedValue(configuredStatus);
    updaterMocks.configureToken.mockResolvedValue(undefined);
    updaterMocks.deleteToken.mockResolvedValue(undefined);
    updaterMocks.checkUpdate.mockResolvedValue(null);
    updaterMocks.installUpdate.mockResolvedValue(undefined);
  });

  afterEach(() => {
    vi.clearAllMocks();
    vi.restoreAllMocks();
    useAppStore.setState({ tabs: [], activeTabId: null });
  });

  it("describes a stored token without claiming the repository is connected", async () => {
    render(<DevUpdaterSettings />);

    expect(
      await screen.findByText(
        "Access saved for nshitritIntel/SessionDock-Dev-Releases",
      ),
    ).toBeInTheDocument();
    expect(screen.queryByText(/Connected to/)).not.toBeInTheDocument();
  });

  it("keeps controls unavailable when the build is updater-disabled", async () => {
    updaterMocks.getStatus.mockResolvedValue({
      ...configuredStatus,
      enabled: false,
      publicKeyConfigured: false,
      tokenConfigured: false,
    });

    render(<DevUpdaterSettings />);

    expect(await screen.findByText("Disabled in this build")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Check for Dev updates" }),
    ).toBeDisabled();
    expect(screen.queryByLabelText(/Fine-grained/)).not.toBeInTheDocument();
  });

  it("clears the token field immediately and stores it through IPC", async () => {
    updaterMocks.getStatus.mockResolvedValue({
      ...configuredStatus,
      tokenConfigured: false,
    });
    render(<DevUpdaterSettings />);

    const tokenInput = await screen.findByLabelText(/Fine-grained/);
    fireEvent.change(tokenInput, {
      target: { value: "github_pat_abcdefghijklmnopqrstuvwxyz123456" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save access" }));

    expect(tokenInput).toHaveValue("");
    await waitFor(() =>
      expect(updaterMocks.configureToken).toHaveBeenCalledWith(
        "github_pat_abcdefghijklmnopqrstuvwxyz123456",
      ),
    );
    expect(
      screen.queryByText("github_pat_abcdefghijklmnopqrstuvwxyz123456"),
    ).not.toBeInTheDocument();
  });

  it("confirms active-session closure and installs only the checked version", async () => {
    useAppStore.setState({ tabs: [connectedTab], activeTabId: connectedTab.id });
    updaterMocks.checkUpdate.mockResolvedValue({
      version: "2.1.3-dev.8",
      notes: "Signed private build",
    });
    const confirm = vi.spyOn(window, "confirm").mockReturnValue(true);
    render(<DevUpdaterSettings />);

    await screen.findByText(`Access saved for ${configuredStatus.repository}`);
    fireEvent.click(
      screen.getByRole("button", { name: "Check for Dev updates" }),
    );
    expect(await screen.findByText("SessionDock Dev 2.1.3-dev.8")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Install and restart" }));

    expect(confirm).toHaveBeenCalledWith(
      expect.stringContaining("close 1 active terminal session"),
    );
    await waitFor(() =>
      expect(updaterMocks.installUpdate).toHaveBeenCalledWith("2.1.3-dev.8"),
    );
  });
});