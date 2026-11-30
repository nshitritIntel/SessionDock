import type { Session } from "../../types";
import {
  countTerminalPanes,
  type TerminalPaneNode,
  type TerminalTab,
  useAppStore,
} from "../../stores/appStore";
import { useTranslation } from "react-i18next";
import { X } from "lucide-react";
import { TerminalView } from "./TerminalView";

interface TerminalPaneLayoutProps {
  activeTab?: TerminalTab;
  tabs: TerminalTab[];
  sessions: Session[];
  visible: boolean;
}

const TERMINAL_PROTOCOLS = new Set(["ssh", "telnet", "serial"]);

export function TerminalPaneLayout({ activeTab, tabs, sessions, visible }: TerminalPaneLayoutProps) {
  const { t } = useTranslation();
  const { splitTabPane, assignPaneSession, closeTabPane, setActivePane } = useAppStore();
  const terminalTabs = tabs.filter((tab) => TERMINAL_PROTOCOLS.has(tab.protocol));
  const layout = activeTab?.paneLayout ?? (activeTab ? {
    type: "pane" as const,
    id: activeTab.id,
    sessionTabId: activeTab.id,
  } : undefined);
  const paneCount = layout ? countTerminalPanes(layout) : 0;
  const frames = layout ? getPaneFrames(layout) : [];
  const assignedTabIds = new Set(frames.flatMap((frame) => frame.sessionTabId ? [frame.sessionTabId] : []));

  return (
    <div className={`absolute inset-0 bg-dock-border ${visible ? "z-10" : "pointer-events-none invisible"}`}>
      {terminalTabs.map((terminalTab) => {
        const frame = frames.find(({ sessionTabId }) => sessionTabId === terminalTab.id);
        const session = sessions.find(({ id }) => id === terminalTab.sessionId);
        const paneId = frame?.paneId ?? terminalTab.id;
        const isActive = frame && paneId === (activeTab?.activePaneId ?? activeTab?.id);
        return (
          <div
            key={terminalTab.id}
            className={`absolute overflow-hidden border border-dock-border bg-dock-bg outline outline-1 -outline-offset-2 ${isActive && paneCount > 1 ? "outline-dock-accent/70" : "outline-transparent"} ${frame ? "" : "pointer-events-none invisible"}`}
            style={frame ? { left: `${frame.left}%`, top: `${frame.top}%`, width: `${frame.width}%`, height: `${frame.height}%` } : undefined}
            onPointerDownCapture={() => activeTab && setActivePane(activeTab.id, paneId)}
          >
            <TerminalView
              tabId={terminalTab.id}
              statusTabId={terminalTab.id}
              host={terminalTab.host}
              port={terminalTab.port ?? session?.port ?? (terminalTab.protocol === "ssh" ? 22 : 23)}
              protocol={terminalTab.protocol}
              username={terminalTab.username ?? session?.username}
              password={terminalTab.password}
              authenticationMethod={session?.authentication_method}
              credentialProfileId={terminalTab.credentialProfileId ?? session?.credential_profile_id}
              privateKeyReference={session?.private_key_reference}
              jumpHostIds={session?.jump_host_ids}
              serialBaudRate={terminalTab.serialBaudRate ?? session?.serial_baud_rate ?? 9600}
              keepaliveInterval={terminalTab.keepaliveInterval ?? session?.keepalive_interval ?? 60}
              reconnectMode={session?.reconnect_mode ?? "disabled"}
              canSplit={Boolean(activeTab) && paneCount < 4}
              canClosePane={Boolean(activeTab) && paneCount > 1}
              onSplitRight={() => activeTab && splitTabPane(activeTab.id, paneId, "horizontal")}
              onSplitDown={() => activeTab && splitTabPane(activeTab.id, paneId, "vertical")}
              onClosePane={() => activeTab && closeTabPane(activeTab.id, paneId)}
              reconnectToken={terminalTab.reconnectPaneId === terminalTab.id ? terminalTab.reconnectToken : undefined}
              disconnectToken={terminalTab.disconnectPaneId === terminalTab.id ? terminalTab.disconnectToken : undefined}
              deviceContext={{
                vendor: session?.vendor,
                deviceType: session?.device_type,
                model: session?.model,
              }}
              initialAuxiliaryPanel={terminalTab.initialAuxiliaryPanel}
              initialTransferProtocol={terminalTab.initialTransferProtocol}
              requestedAuxiliaryPanel={terminalTab.toolPaneId === terminalTab.id ? terminalTab.toolPanel : undefined}
              requestedTransferProtocol={terminalTab.toolPaneId === terminalTab.id ? terminalTab.toolTransferProtocol : undefined}
              toolRequestToken={terminalTab.toolPaneId === terminalTab.id ? terminalTab.toolRequestToken : undefined}
            />
          </div>
        );
      })}
      {activeTab && frames.filter(({ sessionTabId }) => !sessionTabId).map(({ paneId, left, top, width, height }) => (
        <div
          key={paneId}
          className="absolute flex min-h-0 flex-col border border-dock-border bg-dock-bg p-3"
          style={{ left: `${left}%`, top: `${top}%`, width: `${width}%`, height: `${height}%` }}
          onPointerDownCapture={() => setActivePane(activeTab.id, paneId)}
        >
          <div className="flex items-center justify-between border-b border-dock-border pb-2">
            <span className="text-xs font-semibold text-dock-text">{t("terminal.selectSession")}</span>
            <button type="button" onClick={() => closeTabPane(activeTab.id, paneId)} className="p-1 text-dock-text-muted hover:text-dock-text" aria-label={t("terminal.closePane")} title={t("terminal.closePane")}><X size={14} /></button>
          </div>
          <div className="min-h-0 flex-1 overflow-auto py-2">
            {terminalTabs.filter(({ id }) => !assignedTabIds.has(id)).length === 0 ? (
              <p className="text-xs text-dock-text-muted">{t("terminal.noAvailableSessions")}</p>
            ) : terminalTabs.filter(({ id }) => !assignedTabIds.has(id)).map((candidate) => (
              <button
                key={candidate.id}
                type="button"
                onClick={() => assignPaneSession(activeTab.id, paneId, candidate.id)}
                className="flex w-full items-center justify-between border-b border-dock-border/60 px-2 py-2 text-start hover:bg-dock-surface"
              >
                <span className="min-w-0 truncate text-xs font-medium text-dock-text">{candidate.sessionName}</span>
                <span className="ms-3 truncate font-mono text-[10px] text-dock-text-muted" dir="ltr">{candidate.host}</span>
              </button>
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}

interface PaneFrame {
  paneId: string;
  sessionTabId?: string;
  left: number;
  top: number;
  width: number;
  height: number;
}

function getPaneFrames(
  node: TerminalPaneNode,
  left = 0,
  top = 0,
  width = 100,
  height = 100,
): PaneFrame[] {
  if (node.type === "pane") return [{ paneId: node.id, sessionTabId: node.sessionTabId, left, top, width, height }];
  if (node.direction === "horizontal") {
    return [
      ...getPaneFrames(node.children[0], left, top, width / 2, height),
      ...getPaneFrames(node.children[1], left + width / 2, top, width / 2, height),
    ];
  }
  return [
    ...getPaneFrames(node.children[0], left, top, width, height / 2),
    ...getPaneFrames(node.children[1], left, top + height / 2, width, height / 2),
  ];
}