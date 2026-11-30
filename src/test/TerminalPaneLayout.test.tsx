import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { TerminalPaneLayout } from "../components/terminal/TerminalPaneLayout";
import { useAppStore, type TerminalTab } from "../stores/appStore";

vi.mock("zustand/middleware", () => ({
  persist: (initializer: unknown) => initializer,
}));
vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));
vi.mock("../components/terminal/TerminalView", () => ({
  TerminalView: ({ tabId }: { tabId: string }) => <div data-testid={`terminal-${tabId}`} />,
}));

const tabs: TerminalTab[] = [
  {
    id: "tab-a",
    sessionId: "session-a",
    sessionName: "Leaf A",
    host: "192.0.2.10",
    protocol: "ssh",
    status: "connected",
    pinned: false,
    paneLayout: {
      type: "split",
      id: "split-a",
      direction: "horizontal",
      children: [
        { type: "pane", id: "pane-a", sessionTabId: "tab-a" },
        { type: "pane", id: "pane-b", sessionTabId: undefined },
      ],
    },
  },
  {
    id: "tab-b",
    sessionId: "session-b",
    sessionName: "Leaf B",
    host: "192.0.2.20",
    protocol: "ssh",
    status: "connected",
    pinned: false,
  },
];

describe("TerminalPaneLayout", () => {
  beforeEach(() => {
    useAppStore.setState({ tabs, activeTabId: "tab-a" });
  });

  it("mounts each underlying terminal once and assigns an existing session to an empty pane", () => {
    render(<TerminalPaneLayout activeTab={tabs[0]} tabs={tabs} sessions={[]} visible />);

    expect(screen.getAllByTestId("terminal-tab-a")).toHaveLength(1);
    expect(screen.getAllByTestId("terminal-tab-b")).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: /Leaf B/ }));

    const layout = useAppStore.getState().tabs[0].paneLayout!;
    expect(layout.type).toBe("split");
    if (layout.type !== "split") return;
    expect(layout.children[1]).toMatchObject({ id: "pane-b", sessionTabId: "tab-b" });
  });
});