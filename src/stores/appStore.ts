import { create } from "zustand";
import { persist } from "zustand/middleware";
import { storageKey } from "../config/edition";
import { recordSessionOpen } from "../api/commands";
import { useSessionStore } from "./sessionStore";
import { useToastStore } from "./toastStore";
import type { BmcSessionConfig, Protocol } from "../types";

export type ViewMode = "home" | "terminal" | "allSessions" | "favorites" | "recent" | "folder" | "group" | "activeConnections" | "transfers" | "tunnels" | "diagnostics" | "networkHealth" | "notes" | "inventory" | "settings" | "credentials" | "tags";

export type ConnectionStatus =
  | "idle"
  | "connecting"
  | "connected"
  | "disconnected"
  | "auth_failed"
  | "host_key_warning"
  | "timeout"
  | "error"
  | "reconnecting";

export type TerminalSplitDirection = "horizontal" | "vertical";
export type TerminalAuxiliaryPanel = "files" | "tunnels" | "snippets" | "device" | "multiExec" | "vaultCommand";
export type TerminalTransferProtocol = "sftp" | "scp";

export interface TerminalPane {
  type: "pane";
  id: string;
  sessionTabId?: string;
}

export interface TerminalSplit {
  type: "split";
  id: string;
  direction: TerminalSplitDirection;
  ratio?: number;
  children: [TerminalPaneNode, TerminalPaneNode];
}

export type TerminalPaneNode = TerminalPane | TerminalSplit;

export function countTerminalPanes(node: TerminalPaneNode): number {
  return node.type === "pane"
    ? 1
    : countTerminalPanes(node.children[0]) + countTerminalPanes(node.children[1]);
}

export function findFirstTerminalPane(node: TerminalPaneNode): string {
  return node.type === "pane" ? node.id : findFirstTerminalPane(node.children[0]);
}

export function listTerminalPaneIds(node: TerminalPaneNode): string[] {
  return node.type === "pane"
    ? [node.id]
    : [...listTerminalPaneIds(node.children[0]), ...listTerminalPaneIds(node.children[1])];
}

export function splitTerminalPane(
  node: TerminalPaneNode,
  paneId: string,
  direction: TerminalSplitDirection,
  newPaneId: string,
  splitId: string,
): TerminalPaneNode {
  if (node.type === "pane") {
    return node.id === paneId
      ? {
          type: "split",
          id: splitId,
          direction,
          children: [node, { type: "pane", id: newPaneId, sessionTabId: undefined }],
        }
      : node;
  }
  return {
    ...node,
    children: [
      splitTerminalPane(node.children[0], paneId, direction, newPaneId, splitId),
      splitTerminalPane(node.children[1], paneId, direction, newPaneId, splitId),
    ],
  };
}

export function closeTerminalPane(node: TerminalPaneNode, paneId: string): TerminalPaneNode | null {
  if (node.type === "pane") return node.id === paneId ? null : node;
  const first = closeTerminalPane(node.children[0], paneId);
  const second = closeTerminalPane(node.children[1], paneId);
  if (!first) return second;
  if (!second) return first;
  return { ...node, children: [first, second] };
}

export function assignTerminalPaneSession(
  node: TerminalPaneNode,
  paneId: string,
  sessionTabId: string | undefined,
): TerminalPaneNode {
  if (node.type === "pane") {
    return node.id === paneId ? { ...node, sessionTabId } : node;
  }
  return {
    ...node,
    children: [
      assignTerminalPaneSession(node.children[0], paneId, sessionTabId),
      assignTerminalPaneSession(node.children[1], paneId, sessionTabId),
    ],
  };
}

export function clearTerminalPaneSession(node: TerminalPaneNode, sessionTabId: string): TerminalPaneNode {
  if (node.type === "pane") {
    return node.sessionTabId === sessionTabId ? { ...node, sessionTabId: undefined } : node;
  }
  return {
    ...node,
    children: [
      clearTerminalPaneSession(node.children[0], sessionTabId),
      clearTerminalPaneSession(node.children[1], sessionTabId),
    ],
  };
}

export function resizeTerminalSplit(
  node: TerminalPaneNode,
  splitId: string,
  ratio: number,
): TerminalPaneNode {
  if (node.type === "pane") return node;
  if (node.id === splitId) {
    return { ...node, ratio: Math.min(0.9, Math.max(0.1, ratio)) };
  }
  return {
    ...node,
    children: [
      resizeTerminalSplit(node.children[0], splitId, ratio),
      resizeTerminalSplit(node.children[1], splitId, ratio),
    ],
  };
}

export interface TerminalTab {
  id: string;
  sessionId: string;
  sessionName: string;
  host: string;
  port?: number;
  protocol: Protocol;
  username?: string;
  password?: string;
  quickConnectPasswordAuth?: boolean;
  credentialProfileId?: string;
  serialBaudRate?: number;
  keepaliveInterval?: number;
  status: ConnectionStatus;
  paneStatuses?: Record<string, ConnectionStatus>;
  pinned: boolean;
  bmc?: Partial<BmcSessionConfig>;
  paneLayout?: TerminalPaneNode;
  activePaneId?: string;
  reconnectPaneId?: string;
  reconnectToken?: number;
  disconnectPaneId?: string;
  disconnectToken?: number;
  initialAuxiliaryPanel?: TerminalAuxiliaryPanel;
  initialTransferProtocol?: TerminalTransferProtocol;
  toolPaneId?: string;
  toolPanel?: TerminalAuxiliaryPanel;
  toolTransferProtocol?: TerminalTransferProtocol;
  toolRequestToken?: number;
}

interface AppState {
  // UI state
  sidebarWidth: number;
  currentView: ViewMode;
  selectedFolderId: string | null;
  selectedGroupId: string | null;
  commandPaletteOpen: boolean;

  // Tabs
  tabs: TerminalTab[];
  activeTabId: string | null;

  // Actions
  setSidebarWidth: (width: number) => void;
  setCurrentView: (view: ViewMode) => void;
  setSelectedFolderId: (id: string | null) => void;
  setSelectedGroupId: (id: string | null) => void;
  setCommandPaletteOpen: (open: boolean) => void;
  addTab: (tab: TerminalTab) => void;
  removeTab: (id: string) => void;
  setActiveTab: (id: string) => void;
  updateTabStatus: (id: string, status: ConnectionStatus) => void;
  updatePaneStatus: (tabId: string, paneId: string, status: ConnectionStatus) => void;
  reorderTabs: (fromIndex: number, toIndex: number) => void;
  splitTabPane: (tabId: string, paneId: string, direction: TerminalSplitDirection) => void;
  resizeTabSplit: (tabId: string, splitId: string, ratio: number) => void;
  assignPaneSession: (tabId: string, paneId: string, sessionTabId: string) => void;
  closeTabPane: (tabId: string, paneId: string) => void;
  setActivePane: (tabId: string, paneId: string) => void;
  requestTabReconnect: (tabId: string) => void;
  requestPaneReconnect: (tabId: string, paneId: string) => void;
  requestPaneDisconnect: (tabId: string, paneId: string) => void;
  requestPaneTool: (tabId: string, paneId: string, panel: TerminalAuxiliaryPanel, transferProtocol?: TerminalTransferProtocol) => void;
}

export const useAppStore = create<AppState>()(persist((set) => ({
  sidebarWidth: 260,
  currentView: "home",
  selectedFolderId: null,
  selectedGroupId: null,
  commandPaletteOpen: false,
  tabs: [],
  activeTabId: null,

  setSidebarWidth: (width) => set({ sidebarWidth: Math.min(480, Math.max(200, width)) }),
  setCurrentView: (view) => set({ currentView: view }),
  setSelectedFolderId: (id) => set({ selectedFolderId: id }),
  setSelectedGroupId: (id) => set({ selectedGroupId: id }),
  setCommandPaletteOpen: (open) => set({ commandPaletteOpen: open }),

  addTab: (tab) => {
    const target = useSessionStore.getState().sessions.find(session => session.id === tab.sessionId);
    if (target?.inventory_source_id && !target.host) return;
    if (target) {
      void recordSessionOpen(target.id).then(timestamp => {
        useSessionStore.setState(state => ({ sessions: state.sessions.map(session => session.id === target.id ? {
          ...session, last_connected_at: session.last_connected_at && session.last_connected_at > timestamp ? session.last_connected_at : timestamp, connection_count: session.connection_count + 1,
        } : session) }));
      }).catch(() => useToastStore.getState().addToast("error", "Could not record this session in Recent"));
    }
    set((state) => ({
      tabs: [...state.tabs, tab],
      activeTabId: tab.id,
      currentView: "terminal",
    }));
  },

  removeTab: (id) =>
    set((state) => {
      const newTabs = state.tabs
        .filter((tab) => tab.id !== id)
        .map((tab) => tab.paneLayout ? {
          ...tab,
          paneLayout: clearTerminalPaneSession(tab.paneLayout, id),
        } : tab);
      const newActiveId =
        state.activeTabId === id
          ? newTabs[newTabs.length - 1]?.id ?? null
          : state.activeTabId;
      return { tabs: newTabs, activeTabId: newActiveId };
    }),

  setActiveTab: (id) => set({ activeTabId: id }),

  updateTabStatus: (id, status) =>
    set((state) => ({
      tabs: state.tabs.map((t) => (t.id === id ? { ...t, status } : t)),
    })),

  updatePaneStatus: (tabId, paneId, status) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => {
        if (tab.id !== tabId) return tab;
        const paneStatuses = { ...tab.paneStatuses, [paneId]: status };
        const statuses = Object.values(paneStatuses);
        const aggregateStatus = statuses.includes("connected")
          ? "connected"
          : statuses.includes("reconnecting")
            ? "reconnecting"
            : statuses.includes("connecting")
              ? "connecting"
              : status;
        return { ...tab, status: aggregateStatus, paneStatuses };
      }),
    })),

  reorderTabs: (fromIndex, toIndex) =>
    set((state) => {
      const newTabs = [...state.tabs];
      const [moved] = newTabs.splice(fromIndex, 1);
      newTabs.splice(toIndex, 0, moved);
      return { tabs: newTabs };
    }),

  splitTabPane: (tabId, paneId, direction) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => {
        if (tab.id !== tabId) return tab;
        const layout = tab.paneLayout ?? { type: "pane" as const, id: tab.id, sessionTabId: tab.id };
        if (countTerminalPanes(layout) >= 4) return tab;
        const newPaneId = crypto.randomUUID();
        return {
          ...tab,
          paneLayout: splitTerminalPane(layout, paneId, direction, newPaneId, crypto.randomUUID()),
          activePaneId: newPaneId,
        };
      }),
    })),

  resizeTabSplit: (tabId, splitId, ratio) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => tab.id === tabId && tab.paneLayout ? {
        ...tab,
        paneLayout: resizeTerminalSplit(tab.paneLayout, splitId, ratio),
      } : tab),
    })),

  assignPaneSession: (tabId, paneId, sessionTabId) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => tab.id === tabId ? {
        ...tab,
        paneLayout: assignTerminalPaneSession(
          tab.paneLayout ?? { type: "pane", id: tab.id, sessionTabId: tab.id },
          paneId,
          sessionTabId,
        ),
        activePaneId: paneId,
      } : tab),
    })),

  closeTabPane: (tabId, paneId) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => {
        if (tab.id !== tabId) return tab;
        const layout = tab.paneLayout ?? { type: "pane" as const, id: tab.id };
        if (countTerminalPanes(layout) === 1) return tab;
        const nextLayout = closeTerminalPane(layout, paneId);
        if (!nextLayout) return tab;
        return {
          ...tab,
          paneLayout: nextLayout,
          paneStatuses: Object.fromEntries(Object.entries(tab.paneStatuses ?? {}).filter(([id]) => id !== paneId)),
          activePaneId: tab.activePaneId === paneId
            ? findFirstTerminalPane(nextLayout)
            : tab.activePaneId,
        };
      }),
    })),

  setActivePane: (tabId, paneId) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => tab.id === tabId ? { ...tab, activePaneId: paneId } : tab),
    })),

  requestTabReconnect: (tabId) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => tab.id === tabId ? {
        ...tab,
        reconnectPaneId: tab.id,
        reconnectToken: (tab.reconnectToken ?? 0) + 1,
      } : tab),
    })),

  requestPaneReconnect: (tabId, paneId) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => tab.id === tabId ? {
        ...tab,
        activePaneId: paneId,
        reconnectPaneId: paneId,
        reconnectToken: (tab.reconnectToken ?? 0) + 1,
      } : tab),
    })),

  requestPaneDisconnect: (tabId, paneId) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => tab.id === tabId ? {
        ...tab,
        disconnectPaneId: paneId,
        disconnectToken: (tab.disconnectToken ?? 0) + 1,
      } : tab),
    })),

  requestPaneTool: (tabId, paneId, panel, transferProtocol) =>
    set((state) => ({
      activeTabId: tabId,
      currentView: "terminal",
      tabs: state.tabs.map((tab) => tab.id === tabId ? {
        ...tab,
        activePaneId: paneId,
        toolPaneId: paneId,
        toolPanel: panel,
        toolTransferProtocol: transferProtocol,
        toolRequestToken: (tab.toolRequestToken ?? 0) + 1,
      } : tab),
    })),
}), {
  name: storageKey("sessiondock-app-ui"),
  partialize: (state) => ({ sidebarWidth: state.sidebarWidth }),
}));

export function findConnectedSshPane(tabs: TerminalTab[], activeTabId?: string | null): { tabId: string; paneId: string } | undefined {
  const orderedTabs = [...tabs].sort((first, second) => Number(second.id === activeTabId) - Number(first.id === activeTabId));
  for (const tab of orderedTabs) {
    if (tab.protocol !== "ssh" || tab.status !== "connected") continue;
    const explicitStatuses = tab.paneStatuses && Object.keys(tab.paneStatuses).length > 0;
    if (!explicitStatuses || tab.paneStatuses?.[tab.id] === "connected") {
      return { tabId: tab.id, paneId: tab.id };
    }
  }
  return undefined;
}
