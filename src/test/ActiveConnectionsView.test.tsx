import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ActiveConnectionsView } from "../components/views/ActiveConnectionsView";
import { useAppStore } from "../stores/appStore";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock("../api/native", () => ({ nativeInvoke: mocks.invoke }));
vi.mock("zustand/middleware", () => ({
  persist: (initializer: unknown) => initializer,
}));
vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string, values?: { count?: number; index?: number }) => values ? `${key}:${values.count ?? values.index}` : key }),
}));

describe("ActiveConnectionsView", () => {
  beforeEach(() => {
    mocks.invoke.mockReset().mockResolvedValue(undefined);
    useAppStore.setState({
      currentView: "activeConnections",
      activeTabId: null,
      tabs: [{
        id: "tab-1",
        sessionId: "session-1",
        sessionName: "Core switch",
        host: "192.0.2.10",
        port: 22,
        protocol: "ssh",
        username: "operator",
        status: "connected",
        pinned: false,
        paneLayout: {
          type: "split",
          id: "split-1",
          direction: "horizontal",
          children: [
            { type: "pane", id: "pane-1" },
            { type: "pane", id: "pane-2" },
          ],
        },
      }],
    });
  });

  it("lists each underlying connection once and focuses it", () => {
    render(<ActiveConnectionsView />);

    expect(screen.getAllByText("Core switch")).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: "activeConnections.focus" }));

    expect(useAppStore.getState()).toMatchObject({
      activeTabId: "tab-1",
      currentView: "terminal",
    });
    expect(useAppStore.getState().tabs[0].activePaneId).toBe("tab-1");
  });

  it("routes disconnect through the owning terminal pane", () => {
    render(<ActiveConnectionsView />);
    fireEvent.click(screen.getByRole("button", { name: "session.disconnect" }));

    expect(mocks.invoke).not.toHaveBeenCalled();
    expect(useAppStore.getState().tabs[0]).toMatchObject({
      disconnectPaneId: "tab-1",
      disconnectToken: 1,
    });
  });

  it("closes the backend before removing the terminal session", async () => {
    render(<ActiveConnectionsView />);
    fireEvent.click(screen.getByRole("button", { name: "activeConnections.close" }));

    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("close_terminal", {
      tabId: "tab-1",
      protocol: "ssh",
    }));
    expect(useAppStore.getState().tabs).toHaveLength(0);
  });
});