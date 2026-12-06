import { AlertTriangle } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useAppStore } from "../stores/appStore";
import { useSessionStore } from "../stores/sessionStore";
import { HomeView } from "./views/HomeView";
import { SettingsView } from "./views/SettingsView";
import { SessionList } from "./views/SessionList";
import { TerminalTabs } from "./TerminalTabs";
import { TerminalPaneLayout } from "./terminal/TerminalPaneLayout";
import { BmcConsoleView } from "./bmc/BmcConsoleView";
import { VncViewerView } from "./vnc/VncViewerView";
import { CredentialsView } from "./views/CredentialsView";
import { SessionGroupView } from "./views/SessionGroupView";
import { ActiveConnectionsView } from "./views/ActiveConnectionsView";
import { TransfersView } from "./views/TransfersView";
import { TunnelsView } from "./views/TunnelsView";
import { DiagnosticsView } from "./views/DiagnosticsView";
import { NetworkHealthView } from "./views/NetworkHealthView";
import { NotesView } from "./views/NotesView";
import { InventoryView } from "./views/InventoryView";
import { ViewErrorBoundary } from "./ViewErrorBoundary";
import type { Session } from "../types";
import type { InventoryDevice } from "../api/commands";

interface MainContentProps {
  onNewSession: () => void;
  onNewFolder: () => void;
  onQuickConnect: () => void;
  onImport: () => void;
  onScpSession: (session: Session) => void;
  onInventoryConnect: (device: InventoryDevice) => void;
}

export function MainContent({ onNewSession, onNewFolder, onQuickConnect, onImport, onScpSession, onInventoryConnect }: MainContentProps) {
  const { t } = useTranslation();
  const { currentView, tabs, activeTabId, addTab, selectedFolderId, setCurrentView } = useAppStore();
  const { sessions } = useSessionStore();

  const handleConnect = (session: Session) => {
    addTab({
      id: crypto.randomUUID(),
      sessionId: session.id,
      sessionName: session.name,
      host: session.host,
      port: session.port,
      protocol: session.protocol,
      status: "connecting",
      pinned: false,
      bmc: session.protocol === "bmc" ? session : undefined,
    });
  };

  const filteredSessions = selectedFolderId && currentView === "folder"
    ? sessions.filter((s) => s.folder_id === selectedFolderId)
    : sessions;

  const favoriteSessions = sessions.filter((s) => s.favorite);
  const recentSessions = [...sessions]
    .filter((session) => session.last_connected_at)
    .sort((first, second) => (second.last_connected_at || "").localeCompare(first.last_connected_at || ""));
  const activeTab = tabs.find((t) => t.id === activeTabId);
  const terminalTabs = tabs.filter((tab) => tab.protocol === "ssh" || tab.protocol === "telnet" || tab.protocol === "serial");
  const activeTerminalTab = terminalTabs.find((tab) => tab.id === activeTabId);

  const showTerminal = activeTab && currentView === "terminal";

  return (
    <main className="min-w-0 flex-1 flex flex-col overflow-hidden">
      {tabs.length > 0 && <TerminalTabs />}

      <div className="flex-1 overflow-hidden relative">
        {terminalTabs.length > 0 && (
          <TerminalPaneLayout
            activeTab={activeTerminalTab}
            tabs={terminalTabs}
            sessions={sessions}
            visible={showTerminal === true && Boolean(activeTerminalTab)}
          />
        )}
        {/* Terminal layer — always mounted for each tab, visibility toggled */}
        {tabs.filter((tab) => tab.protocol === "vnc" || tab.protocol === "bmc").map((tab) => {
          const sess = sessions.find((s) => s.id === tab.sessionId);
          return (
            <div
              key={tab.id}
              className={`absolute inset-0 ${showTerminal && tab.id === activeTabId ? "z-10" : "z-0 hidden"}`}
            >
              {tab.protocol === "vnc" ? (
                <VncViewerView tab={tab} session={sess} active={showTerminal === true && tab.id === activeTabId} />
              ) : (
                <BmcConsoleView tab={tab} active={showTerminal === true && tab.id === activeTabId} />
              )}
            </div>
          );
        })}

        {/* Views layer */}
        <div className={`absolute inset-0 ${showTerminal ? "hidden" : "z-10"}`}>
          <ViewErrorBoundary
            key={currentView}
            fallback={(
              <div className="flex h-full items-center justify-center px-6">
                <div className="max-w-md text-center">
                  <AlertTriangle className="mx-auto mb-3 text-dock-warning" size={24} />
                  <h2 className="text-sm font-semibold text-dock-text">{t("viewError.title")}</h2>
                  <p className="mt-1 text-xs text-dock-text-muted">{t("viewError.message")}</p>
                  <button type="button" className="mt-4 rounded-md bg-dock-accent px-3 py-2 text-xs font-medium text-white hover:bg-dock-accent-hover" onClick={() => setCurrentView("home")}>{t("viewError.returnHome")}</button>
                </div>
              </div>
            )}
          >
            {currentView === "settings" ? (
              <SettingsView />
            ) : currentView === "credentials" ? (
              <CredentialsView />
            ) : currentView === "group" ? (
              <SessionGroupView />
            ) : currentView === "activeConnections" ? (
              <ActiveConnectionsView />
            ) : currentView === "transfers" ? (
              <TransfersView onQuickConnect={onQuickConnect} />
            ) : currentView === "tunnels" ? (
              <TunnelsView onQuickConnect={onQuickConnect} />
            ) : currentView === "diagnostics" ? (
              <DiagnosticsView onQuickConnect={onQuickConnect} />
            ) : currentView === "networkHealth" ? (
              <NetworkHealthView />
            ) : currentView === "notes" ? (
              <NotesView />
            ) : currentView === "inventory" ? (
              <InventoryView onConnect={onInventoryConnect} />
            ) : currentView === "allSessions" ? (
              <SessionList sessions={sessions} title="All Sessions" onConnect={handleConnect} onScpConnect={onScpSession} />
            ) : currentView === "favorites" ? (
              <SessionList sessions={favoriteSessions} title="Favorites" onConnect={handleConnect} onScpConnect={onScpSession} />
            ) : currentView === "recent" ? (
              <SessionList sessions={recentSessions} title="Recent Sessions" onConnect={handleConnect} onScpConnect={onScpSession} />
            ) : currentView === "folder" ? (
              <SessionList sessions={filteredSessions} title="Folder Sessions" onConnect={handleConnect} onScpConnect={onScpSession} />
            ) : (
              <HomeView onNewSession={onNewSession} onNewFolder={onNewFolder} onQuickConnect={onQuickConnect} onImport={onImport} />
            )}
          </ViewErrorBoundary>
        </div>
      </div>
    </main>
  );
}
