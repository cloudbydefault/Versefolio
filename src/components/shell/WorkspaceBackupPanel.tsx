import { save, open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { api } from "../../api/client";
import { useReadingSettings } from "../../hooks/useReadingSettings";
import { useTheme } from "../../hooks/useTheme";
import { Button } from "../ui";

export function WorkspaceBackupPanel({
  onPrepareRestore,
  onRestored,
}: {
  onPrepareRestore?: () => Promise<void>;
  onRestored?: () => Promise<void>;
}) {
  const { theme } = useTheme();
  const { settings } = useReadingSettings();
  const [status, setStatus] = useState<string | null>(null);

  const uiPrefs = () => ({
    theme,
    reading_settings: settings,
    search_history: JSON.parse(localStorage.getItem("vf-search-history") ?? "[]"),
    inspector_collapsed: localStorage.getItem("vf-inspector-collapsed") === "1",
  });

  return (
    <section className="library-panel" aria-labelledby="workspace-backup-heading">
      <h3 id="workspace-backup-heading">Personal workspace backup</h3>
      <p style={{ fontSize: 13, color: "var(--color-text-secondary)" }}>
        Backs up Spaces, captures, notes, tags, and workspace settings. Does not include the Scripture corpus or
        imported LSG annotation JSONL.
      </p>
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", marginTop: 12 }}>
        <Button
          variant="primary"
          size="sm"
          onClick={async () => {
            const dest = await save({
              title: "Save workspace backup",
              defaultPath: `versefolio-workspace-${new Date().toISOString().slice(0, 10)}.sqlite`,
              filters: [{ name: "SQLite", extensions: ["sqlite"] }],
            });
            if (!dest) return;
            const manifest = await api.workspaceCreateBackup(dest, uiPrefs());
            setStatus(
              `Backup saved (${manifest.space_count} spaces, ${manifest.space_item_count} items). Sidecar metadata written next to the file.`,
            );
          }}
        >
          Create backup…
        </Button>
        <Button
          variant="ghost"
          size="sm"
          onClick={async () => {
            const file = await open({
              title: "Restore workspace backup",
              filters: [{ name: "SQLite", extensions: ["sqlite"] }],
              multiple: false,
            });
            if (!file || Array.isArray(file)) return;
            const preview = await api.workspaceRestorePreview(file);
            if (!preview.compatible) {
              setStatus("Backup is not compatible with this app version.");
              return;
            }
            const ok = window.confirm(
              `Restore workspace from backup?\n\nSpaces: ${preview.manifest.space_count}\nItems: ${preview.manifest.space_item_count}\n\nA safety copy of the current workspace is kept before restore.`,
            );
            if (!ok) return;
            await onPrepareRestore?.();
            const safety = await api.workspaceRestore(file);
            await onRestored?.();
            setStatus(`Restored. Safety copy: ${safety}`);
          }}
        >
          Restore backup…
        </Button>
      </div>
      {status && (
        <p style={{ marginTop: 8, fontSize: 12, color: "var(--color-text-secondary)" }} role="status">
          {status}
        </p>
      )}
    </section>
  );
}