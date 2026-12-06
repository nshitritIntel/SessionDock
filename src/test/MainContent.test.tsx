import { render, screen, waitFor } from "@testing-library/react";
import { recordSessionOpen } from "../api/commands";
import type { Session } from "../types";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { MainContent } from "../components/MainContent";
import { useAppStore } from "../stores/appStore";
import { useSessionStore } from "../stores/sessionStore";

vi.mock("../components/TerminalTabs", () => ({ TerminalTabs: () => <div>terminal-tabs</div> }));
vi.mock("../api/commands", async original => ({ ...await original<typeof import("../api/commands")>(), recordSessionOpen: vi.fn() }));
vi.mock("../components/terminal/TerminalPaneLayout", () => ({
  TerminalPaneLayout: ({ visible }: { visible: boolean }) => <div data-testid="terminal-pane" className={visible ? "z-10" : "hidden"} />,
}));
vi.mock("../components/views/SessionList", () => ({ SessionList: ({ title, sessions }: { title: string; sessions: Session[] }) => <div><span>{title}</span><output>{sessions.map(session => session.name).join(",")}</output></div> }));
vi.mock("../components/views/HomeView", () => ({ HomeView: () => <div>home-view</div> }));
vi.mock("../components/views/SettingsView", () => ({ SettingsView: () => null }));
vi.mock("../components/views/CredentialsView", () => ({ CredentialsView: () => null }));
vi.mock("../components/views/SessionGroupView", () => ({ SessionGroupView: () => null }));
vi.mock("../components/views/ActiveConnectionsView", () => ({ ActiveConnectionsView: () => null }));
vi.mock("../components/views/TransfersView", () => ({ TransfersView: () => null }));
vi.mock("../components/views/TunnelsView", () => ({ TunnelsView: () => null }));
vi.mock("../components/views/DiagnosticsView", () => ({ DiagnosticsView: () => null }));
vi.mock("../components/bmc/BmcConsoleView", () => ({ BmcConsoleView: () => null }));
vi.mock("../components/vnc/VncViewerView", () => ({ VncViewerView: () => null }));

const props = {
  onNewSession: vi.fn(),
  onNewFolder: vi.fn(),
  onQuickConnect: vi.fn(),
  onImport: vi.fn(),
  onScpSession: vi.fn(),
  onInventoryConnect: vi.fn(),
};

describe("MainContent", () => {
  beforeEach(() => {
    useSessionStore.setState({ sessions: [] });
    useAppStore.setState({
      currentView: "recent",
      activeTabId: "tab-1",
      tabs: [{
        id: "tab-1",
        sessionId: "session-1",
        sessionName: "Core switch",
        host: "192.0.2.10",
        protocol: "ssh",
        status: "connected",
        pinned: false,
      }],
    });
  });

  it.each([
    ["favorites", "Favorites"],
    ["recent", "Recent Sessions"],
    ["allSessions", "All Sessions"],
  ] as const)("shows %s instead of an open terminal when selected", (currentView, title) => {
    useAppStore.setState({ currentView });
    render(<MainContent {...props} />);

    expect(screen.getByText(title).parentElement).not.toHaveClass("hidden");
    expect(screen.getByTestId("terminal-pane")).toHaveClass("hidden");
  });

  it("shows the open terminal only in terminal view", () => {
    useAppStore.setState({ currentView: "terminal" });
    render(<MainContent {...props} />);

    expect(screen.getByTestId("terminal-pane")).toHaveClass("z-10");
  });

  it("records both saved and Inventory tab opens and orders Recent newest first", async () => {
    const base = useAppStore.getState().tabs[0];
    const sessions = [{id:"saved", name:"Saved"}, {id:"inventory", name:"Inventory", inventory_source_id:"source"}].map(session => ({ ...session, host:base.host, connection_count:0 } as Session));
    useSessionStore.setState({sessions});
    vi.mocked(recordSessionOpen).mockResolvedValueOnce("2026-12-01T00:00:00Z").mockResolvedValueOnce("2026-12-02T00:00:00Z");
    for (const session of sessions) useAppStore.getState().addTab({...base, id:session.id, sessionId:session.id});
    await waitFor(() => expect(useSessionStore.getState().sessions.every(session => session.connection_count === 1)).toBe(true));
    useAppStore.getState().setCurrentView("recent");
    render(<MainContent {...props} />);
    expect(screen.getByText("Inventory,Saved")).toBeInTheDocument();
  });
});