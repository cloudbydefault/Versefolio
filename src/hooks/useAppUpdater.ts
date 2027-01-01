import { useCallback, useEffect, useRef, useState } from "react";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { api } from "../api/client";

export type UpdaterPhase =
  | "idle"
  | "checking"
  | "available"
  | "downloading"
  | "ready"
  | "error"
  | "offline";

export function useAppUpdater(options: { autoCheck?: boolean; onRequireSaveFlush?: () => Promise<void> }) {
  const { autoCheck = true, onRequireSaveFlush } = options;
  const [phase, setPhase] = useState<UpdaterPhase>("idle");
  const [update, setUpdate] = useState<Update | null>(null);
  const [progress, setProgress] = useState(0);
  const [message, setMessage] = useState<string | null>(null);
  const checkedOnce = useRef(false);

  const checkForUpdates = useCallback(async (manual = false) => {
    setPhase("checking");
    setMessage(null);
    try {
      const found = await check();
      if (!found) {
        setUpdate(null);
        setPhase("idle");
        if (manual) setMessage("You are on the latest version for this update channel.");
        return null;
      }
      setUpdate(found);
      setPhase("available");
      setMessage(`Version ${found.version} is available.`);
      return found;
    } catch (e) {
      const text = e instanceof Error ? e.message : String(e);
      if (/network|fetch|offline|dns|connect/i.test(text)) {
        setPhase("offline");
        if (manual) setMessage("Could not reach the update server. You can try again when online.");
      } else {
        setPhase("error");
        setMessage(text);
      }
      return null;
    }
  }, []);

  const downloadAndInstall = useCallback(async () => {
    if (!update) return;
    setPhase("downloading");
    setProgress(0);
    try {
      await onRequireSaveFlush?.();
      await api.updaterPrepareWorkspaceBackup();
      let downloaded = 0;
      let total = 0;
      await update.downloadAndInstall((event) => {
        if (event.event === "Started" && event.data.contentLength) {
          total = event.data.contentLength;
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          if (total > 0) setProgress(Math.min(100, Math.round((downloaded / total) * 100)));
        } else if (event.event === "Finished") {
          setProgress(100);
        }
      });
      setPhase("ready");
      await relaunch();
    } catch (e) {
      setPhase("error");
      setMessage(e instanceof Error ? e.message : String(e));
    }
  }, [onRequireSaveFlush, update]);

  useEffect(() => {
    if (!autoCheck || checkedOnce.current) return;
    checkedOnce.current = true;
    const t = window.setTimeout(() => void checkForUpdates(false), 4000);
    return () => window.clearTimeout(t);
  }, [autoCheck, checkForUpdates]);

  return {
    phase,
    update,
    progress,
    message,
    checkForUpdates,
    downloadAndInstall,
    setMessage,
  };
}