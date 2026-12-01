import type { DownloadEvent, Update } from "@tauri-apps/plugin-updater";
import { restartMonitorWorkerAfterUpdateFailure, stopMonitorWorkerForUpdate } from "../api/commands";

export type UpdateInstallPhase = "downloading" | "stopping-monitoring" | "installing";

export const UPDATE_DOWNLOAD_TIMEOUT_MS = 120_000;

export async function installUpdate(
  update: Update,
  onDownload: (event: DownloadEvent) => void,
  onPhase: (phase: UpdateInstallPhase) => void,
): Promise<void> {
  onPhase("downloading");
  try {
    await update.download(onDownload, { timeout: UPDATE_DOWNLOAD_TIMEOUT_MS });
  } catch {
    throw new Error(
      "Unable to download the update. Check your network or proxy connection, then retry.",
    );
  }
  let monitorWorkerStopped = false;
  try {
    onPhase("stopping-monitoring");
    await stopMonitorWorkerForUpdate();
    monitorWorkerStopped = true;
    onPhase("installing");
    await update.install({ restartAfterInstall: true });
  } catch (error) {
    if (monitorWorkerStopped) {
      try {
        await restartMonitorWorkerAfterUpdateFailure();
      } catch (restartError) {
        throw new Error(
          `Update failed (${String(error)}), and background monitoring could not restart (${String(restartError)})`,
        );
      }
    }
    throw error;
  }
}