import { useEffect, useRef } from "react";
import type { Session } from "../../types";
import {
  countTerminalPanes,
  type TerminalTab,
  useAppStore,
} from "../../stores/appStore";
import { useTranslation } from "react-i18next";
import { X } from "lucide-react";
import { TerminalView } from "./TerminalView";
import { getPaneGeometry, type DividerFrame } from "./terminalPaneGeometry";

interface TerminalPaneLayoutProps {
  activeTab?: TerminalTab;
  tabs: TerminalTab[];
  sessions: Session[];
  visible: boolean;
}

const TERMINAL_PROTOCOLS = new Set(["ssh", "telnet", "serial"]);
interface SplitDrag {
  divider: DividerFrame;
}

export function TerminalPaneLayout({
  activeTab,
  tabs,
  sessions,
  visible,
}: TerminalPaneLayoutProps) {
  const { t } = useTranslation();
  const {
    splitTabPane,
    resizeTabSplit,
    assignPaneSession,
    closeTabPane,
    setActivePane,
  } = useAppStore();
  const layoutRef = useRef<HTMLDivElement>(null);
  const dragRef = useRef<SplitDrag>();
  const terminalTabs = tabs.filter((tab) =>
    TERMINAL_PROTOCOLS.has(tab.protocol),
  );
  const layout =
    activeTab?.paneLayout ??
    (activeTab
      ? {
          type: "pane" as const,
          id: activeTab.id,
          sessionTabId: activeTab.id,
        }
      : undefined);
  const paneCount = layout ? countTerminalPanes(layout) : 0;
  const geometry = layout
    ? getPaneGeometry(layout)
    : { panes: [], dividers: [] };
  const frames = geometry.panes;
  const assignedTabIds = new Set(
    frames.flatMap((frame) => (frame.sessionTabId ? [frame.sessionTabId] : [])),
  );

  useEffect(() => {
    const stopDragging = () => {
      if (!dragRef.current) return;
      dragRef.current = undefined;
      document.body.style.removeProperty("cursor");
      document.body.style.removeProperty("user-select");
    };
    const resizeFromPointer = (event: PointerEvent) => {
      const drag = dragRef.current;
      const bounds = layoutRef.current?.getBoundingClientRect();
      if (!drag || !bounds) return;
      const { divider } = drag;
      const horizontal = divider.direction === "horizontal";
      const start = horizontal
        ? bounds.left + (divider.left / 100) * bounds.width
        : bounds.top + (divider.top / 100) * bounds.height;
      const span = horizontal
        ? (divider.width / 100) * bounds.width
        : (divider.height / 100) * bounds.height;
      const firstMinimum = horizontal
        ? divider.firstMinimumWidth
        : divider.firstMinimumHeight;
      const secondMinimum = horizontal
        ? divider.secondMinimumWidth
        : divider.secondMinimumHeight;
      const minimumRatio =
        span >= firstMinimum + secondMinimum ? firstMinimum / span : 0.1;
      const maximumRatio =
        span >= firstMinimum + secondMinimum ? 1 - secondMinimum / span : 0.9;
      const pointer = horizontal ? event.clientX : event.clientY;
      resizeTabSplit(
        activeTab?.id ?? "",
        divider.splitId,
        Math.min(
          maximumRatio,
          Math.max(minimumRatio, (pointer - start) / span),
        ),
      );
    };
    document.addEventListener("pointermove", resizeFromPointer);
    document.addEventListener("pointerup", stopDragging);
    document.addEventListener("pointercancel", stopDragging);
    return () => {
      document.removeEventListener("pointermove", resizeFromPointer);
      document.removeEventListener("pointerup", stopDragging);
      document.removeEventListener("pointercancel", stopDragging);
      stopDragging();
    };
  }, [activeTab?.id, resizeTabSplit]);

  return (
    <div
      ref={layoutRef}
      className={`absolute inset-0 bg-dock-border ${visible ? "z-10" : "pointer-events-none invisible"}`}
    >
      {terminalTabs.map((terminalTab) => {
        const frame = frames.find(
          ({ sessionTabId }) => sessionTabId === terminalTab.id,
        );
        const session = sessions.find(({ id }) => id === terminalTab.sessionId);
        const paneId = frame?.paneId ?? terminalTab.id;
        const isActive =
          frame && paneId === (activeTab?.activePaneId ?? activeTab?.id);
        return (
          <div
            key={terminalTab.id}
            className={`absolute overflow-hidden border border-dock-border bg-dock-bg outline outline-1 -outline-offset-2 ${isActive && paneCount > 1 ? "outline-dock-accent/70" : "outline-transparent"} ${frame ? "" : "pointer-events-none invisible"}`}
            style={
              frame
                ? {
                    left: `${frame.left}%`,
                    top: `${frame.top}%`,
                    width: `${frame.width}%`,
                    height: `${frame.height}%`,
                  }
                : undefined
            }
            onPointerDownCapture={() =>
              activeTab && setActivePane(activeTab.id, paneId)
            }
          >
            <TerminalView
              tabId={terminalTab.id}
              statusTabId={terminalTab.id}
              host={terminalTab.host}
              port={
                terminalTab.port ??
                session?.port ??
                (terminalTab.protocol === "ssh" ? 22 : 23)
              }
              protocol={terminalTab.protocol}
              username={terminalTab.quickConnectPasswordAuth ? terminalTab.username : terminalTab.username ?? session?.username}
              password={terminalTab.password}
              authenticationMethod={terminalTab.quickConnectPasswordAuth ? "password" : session?.authentication_method}
              credentialProfileId={
                terminalTab.quickConnectPasswordAuth ? terminalTab.credentialProfileId : terminalTab.credentialProfileId ??
                session?.credential_profile_id
              }
              privateKeyReference={terminalTab.quickConnectPasswordAuth ? undefined : session?.private_key_reference}
              jumpHostIds={session?.jump_host_ids}
              serialBaudRate={
                terminalTab.serialBaudRate ?? session?.serial_baud_rate ?? 9600
              }
              keepaliveInterval={
                terminalTab.keepaliveInterval ??
                session?.keepalive_interval ??
                60
              }
              reconnectMode={session?.reconnect_mode ?? "disabled"}
              canSplit={Boolean(activeTab) && paneCount < 4}
              canClosePane={Boolean(activeTab) && paneCount > 1}
              onSplitRight={() =>
                activeTab && splitTabPane(activeTab.id, paneId, "horizontal")
              }
              onSplitDown={() =>
                activeTab && splitTabPane(activeTab.id, paneId, "vertical")
              }
              onClosePane={() =>
                activeTab && closeTabPane(activeTab.id, paneId)
              }
              reconnectToken={
                terminalTab.reconnectPaneId === terminalTab.id
                  ? terminalTab.reconnectToken
                  : undefined
              }
              disconnectToken={
                terminalTab.disconnectPaneId === terminalTab.id
                  ? terminalTab.disconnectToken
                  : undefined
              }
              deviceContext={{
                vendor: session?.vendor,
                deviceType: session?.device_type,
                model: session?.model,
              }}
              initialAuxiliaryPanel={terminalTab.initialAuxiliaryPanel}
              initialTransferProtocol={terminalTab.initialTransferProtocol}
              requestedAuxiliaryPanel={
                terminalTab.toolPaneId === terminalTab.id
                  ? terminalTab.toolPanel
                  : undefined
              }
              requestedTransferProtocol={
                terminalTab.toolPaneId === terminalTab.id
                  ? terminalTab.toolTransferProtocol
                  : undefined
              }
              toolRequestToken={
                terminalTab.toolPaneId === terminalTab.id
                  ? terminalTab.toolRequestToken
                  : undefined
              }
            />
          </div>
        );
      })}
      {activeTab &&
        frames
          .filter(({ sessionTabId }) => !sessionTabId)
          .map(({ paneId, left, top, width, height }) => (
            <div
              key={paneId}
              className="absolute flex min-h-0 flex-col border border-dock-border bg-dock-bg p-3"
              style={{
                left: `${left}%`,
                top: `${top}%`,
                width: `${width}%`,
                height: `${height}%`,
              }}
              onPointerDownCapture={() => setActivePane(activeTab.id, paneId)}
            >
              <div className="flex items-center justify-between border-b border-dock-border pb-2">
                <span className="text-xs font-semibold text-dock-text">
                  {t("terminal.selectSession")}
                </span>
                <button
                  type="button"
                  onClick={() => closeTabPane(activeTab.id, paneId)}
                  className="p-1 text-dock-text-muted hover:text-dock-text"
                  aria-label={t("terminal.closePane")}
                  title={t("terminal.closePane")}
                >
                  <X size={14} />
                </button>
              </div>
              <div className="min-h-0 flex-1 overflow-auto py-2">
                {terminalTabs.filter(({ id }) => !assignedTabIds.has(id))
                  .length === 0 ? (
                  <p className="text-xs text-dock-text-muted">
                    {t("terminal.noAvailableSessions")}
                  </p>
                ) : (
                  terminalTabs
                    .filter(({ id }) => !assignedTabIds.has(id))
                    .map((candidate) => (
                      <button
                        key={candidate.id}
                        type="button"
                        onClick={() =>
                          assignPaneSession(activeTab.id, paneId, candidate.id)
                        }
                        className="flex w-full items-center justify-between border-b border-dock-border/60 px-2 py-2 text-start hover:bg-dock-surface"
                      >
                        <span className="min-w-0 truncate text-xs font-medium text-dock-text">
                          {candidate.sessionName}
                        </span>
                        <span
                          className="ms-3 truncate font-mono text-[10px] text-dock-text-muted"
                          dir="ltr"
                        >
                          {candidate.host}
                        </span>
                      </button>
                    ))
                )}
              </div>
            </div>
          ))}
      {activeTab &&
        geometry.dividers.map((divider) => {
          const horizontal = divider.direction === "horizontal";
          return (
            <div
              key={divider.splitId}
              role="separator"
              aria-orientation={horizontal ? "vertical" : "horizontal"}
              aria-valuemin={10}
              aria-valuemax={90}
              aria-valuenow={Math.round(divider.ratio * 100)}
              tabIndex={0}
              data-testid={`terminal-divider-${divider.splitId}`}
              className={`group absolute z-20 touch-none outline-none ${horizontal ? "w-2 -translate-x-1 cursor-col-resize" : "h-2 -translate-y-1 cursor-row-resize"}`}
              style={
                horizontal
                  ? {
                      left: `${divider.left + divider.width * divider.ratio}%`,
                      top: `${divider.top}%`,
                      height: `${divider.height}%`,
                    }
                  : {
                      left: `${divider.left}%`,
                      top: `${divider.top + divider.height * divider.ratio}%`,
                      width: `${divider.width}%`,
                    }
              }
              onPointerDown={(event) => {
                event.preventDefault();
                dragRef.current = { divider };
                document.body.style.cursor = horizontal
                  ? "col-resize"
                  : "row-resize";
                document.body.style.userSelect = "none";
              }}
              onDoubleClick={() =>
                resizeTabSplit(activeTab.id, divider.splitId, 0.5)
              }
              onKeyDown={(event) => {
                const decrease = horizontal
                  ? event.key === "ArrowLeft"
                  : event.key === "ArrowUp";
                const increase = horizontal
                  ? event.key === "ArrowRight"
                  : event.key === "ArrowDown";
                if (!decrease && !increase) return;
                event.preventDefault();
                resizeTabSplit(
                  activeTab.id,
                  divider.splitId,
                  divider.ratio + (increase ? 0.02 : -0.02),
                );
              }}
            >
              <span
                className={`absolute bg-dock-text-muted/40 transition-colors group-hover:bg-dock-accent group-focus:bg-dock-accent ${horizontal ? "inset-y-0 left-1/2 w-px -translate-x-1/2" : "inset-x-0 top-1/2 h-px -translate-y-1/2"}`}
              />
            </div>
          );
        })}
    </div>
  );
}
