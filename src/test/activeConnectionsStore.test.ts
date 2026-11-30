import { beforeEach, describe, expect, it, vi } from "vitest";
import { listTerminalPaneIds, useAppStore } from "../stores/appStore";

vi.mock("zustand/middleware", () => ({
  persist: (initializer: unknown) => initializer,
}));

describe("active connection store actions", () => {
  beforeEach(() => {
    useAppStore.setState({
      tabs: [{
        id: "tab-1",
        sessionId: "session-1",
        sessionName: "Core",
        host: "192.0.2.10",
        protocol: "ssh",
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
      activeTabId: null,
    });
  });

  it("flattens split panes in display order", () => {
    const layout = useAppStore.getState().tabs[0].paneLayout!;
    expect(listTerminalPaneIds(layout)).toEqual(["pane-1", "pane-2"]);
  });

  it("creates an unassigned pane instead of duplicating the current session", () => {
    useAppStore.setState({
      tabs: [{
        id: "tab-1",
        sessionId: "session-1",
        sessionName: "Core",
        host: "192.0.2.10",
        protocol: "ssh",
        status: "connected",
        pinned: false,
      }],
    });

    useAppStore.getState().splitTabPane("tab-1", "tab-1", "horizontal");

    const layout = useAppStore.getState().tabs[0].paneLayout!;
    expect(layout.type).toBe("split");
    if (layout.type !== "split") return;
    expect(layout.children[0]).toMatchObject({ type: "pane", id: "tab-1", sessionTabId: "tab-1" });
    expect(layout.children[1]).toMatchObject({ type: "pane", sessionTabId: undefined });
  });

  it("clears layout assignments when the underlying session closes", () => {
    useAppStore.setState((state) => ({
      tabs: [
        state.tabs[0],
        {
          id: "tab-2",
          sessionId: "session-2",
          sessionName: "Server",
          host: "192.0.2.20",
          protocol: "ssh",
          status: "connected",
          pinned: false,
          paneLayout: {
            type: "split",
            id: "split-2",
            direction: "horizontal",
            children: [
              { type: "pane", id: "pane-a", sessionTabId: "tab-2" },
              { type: "pane", id: "pane-b", sessionTabId: "tab-1" },
            ],
          },
        },
      ],
    }));

    useAppStore.getState().removeTab("tab-1");

    const layout = useAppStore.getState().tabs[0].paneLayout!;
    expect(layout.type).toBe("split");
    if (layout.type !== "split") return;
    expect(layout.children[1]).toMatchObject({ sessionTabId: undefined });
  });

  it("targets explicit reconnect and disconnect signals to one pane", () => {
    useAppStore.getState().requestPaneReconnect("tab-1", "pane-2");
    useAppStore.getState().requestPaneDisconnect("tab-1", "pane-1");

    const tab = useAppStore.getState().tabs[0];
    expect(tab).toMatchObject({
      activePaneId: "pane-2",
      reconnectPaneId: "pane-2",
      reconnectToken: 1,
      disconnectPaneId: "pane-1",
      disconnectToken: 1,
    });
  });

  it("targets tab reconnects to the underlying connection instead of a visual pane", () => {
    useAppStore.setState((state) => ({
      tabs: state.tabs.map((tab) => ({ ...tab, activePaneId: "pane-2" })),
    }));

    useAppStore.getState().requestTabReconnect("tab-1");

    expect(useAppStore.getState().tabs[0]).toMatchObject({
      reconnectPaneId: "tab-1",
      reconnectToken: 1,
    });
  });

  it("keeps split-pane status independent and aggregates the tab", () => {
    useAppStore.getState().updatePaneStatus("tab-1", "pane-1", "connected");
    useAppStore.getState().updatePaneStatus("tab-1", "pane-2", "disconnected");

    expect(useAppStore.getState().tabs[0]).toMatchObject({
      status: "connected",
      paneStatuses: {
        "pane-1": "connected",
        "pane-2": "disconnected",
      },
    });
  });
});