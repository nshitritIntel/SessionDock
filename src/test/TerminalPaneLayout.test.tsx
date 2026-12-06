import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { TerminalPaneLayout } from "../components/terminal/TerminalPaneLayout";
import { getPaneGeometry } from "../components/terminal/terminalPaneGeometry";
import { useAppStore, type TerminalTab } from "../stores/appStore";
import type { Session } from "../types";

vi.mock("zustand/middleware", () => ({
  persist: (initializer: unknown) => initializer,
}));
vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));
vi.mock("../components/terminal/TerminalView", () => ({
  TerminalView: ({ tabId, authenticationMethod, credentialProfileId, privateKeyReference }: { tabId: string; authenticationMethod?: string; credentialProfileId?: string; privateKeyReference?: string }) => <div data-testid={`terminal-${tabId}`} data-method={authenticationMethod} data-profile={credentialProfileId} data-key={privateKeyReference} />,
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

  it.each([undefined, "selected-profile"])("keeps Quick Connect password authentication and profile %s for a saved target", credentialProfileId => {
    const tab = { ...tabs[0], quickConnectPasswordAuth: true, credentialProfileId };
    const saved = { id: tab.sessionId, authentication_method: "private_key", credential_profile_id: "saved-profile", private_key_reference: "saved-key" } as Session;
    render(<TerminalPaneLayout activeTab={tab} tabs={[tab]} sessions={[saved]} visible />);
    const terminal = screen.getByTestId("terminal-tab-a");
    expect(terminal.getAttribute("data-method")).toBe("password");
    expect(terminal.getAttribute("data-profile")).toBe(credentialProfileId ?? null);
    expect(terminal.hasAttribute("data-key")).toBe(false);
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

  it("resizes a split without remounting or reassigning sessions", () => {
    render(<TerminalPaneLayout activeTab={tabs[0]} tabs={tabs} sessions={[]} visible />);

    fireEvent.keyDown(screen.getByRole("separator"), { key: "ArrowRight" });

    const layout = useAppStore.getState().tabs[0].paneLayout!;
    expect(layout).toMatchObject({ id: "split-a", ratio: 0.52 });
    expect(screen.getAllByTestId("terminal-tab-a")).toHaveLength(1);
    expect(screen.getAllByTestId("terminal-tab-b")).toHaveLength(1);
  });

  it("applies independent ratios to nested mixed-direction splits", () => {
    const geometry = getPaneGeometry({
      type: "split",
      id: "outer",
      direction: "horizontal",
      ratio: 0.6,
      children: [
        { type: "pane", id: "left", sessionTabId: "tab-a" },
        {
          type: "split",
          id: "inner",
          direction: "vertical",
          ratio: 0.25,
          children: [
            { type: "pane", id: "top", sessionTabId: "tab-b" },
            { type: "pane", id: "bottom" },
          ],
        },
      ],
    });

    expect(geometry.panes).toEqual([
      expect.objectContaining({ paneId: "left", width: 60, height: 100 }),
      expect.objectContaining({ paneId: "top", left: 60, top: 0, width: 40, height: 25 }),
      expect.objectContaining({ paneId: "bottom", left: 60, top: 25, width: 40, height: 75 }),
    ]);
    expect(geometry.dividers.map(({ splitId, ratio }) => [splitId, ratio])).toEqual([
      ["outer", 0.6],
      ["inner", 0.25],
    ]);
  });
});