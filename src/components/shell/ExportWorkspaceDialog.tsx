import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { api } from "../../api/client";
import type { SpaceSummary, WorkspaceExportPreview } from "../../types";
import { Button, Label, Select } from "../ui";

export function ExportWorkspaceDialog({
  open: isOpen,
  spaces,
  onClose,
}: {
  open: boolean;
  spaces: SpaceSummary[];
  onClose: () => void;
}) {
  const [spaceId, setSpaceId] = useState("");
  const [includeDescendants, setIncludeDescendants] = useState(true);
  const [preview, setPreview] = useState<WorkspaceExportPreview | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  if (!isOpen) return null;

  const destination = preview?.destination;

  return (
    <div className="vf-modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="vf-modal-card vf-modal-card--wide"
        role="dialog"
        aria-labelledby="export-workspace-title"
        onClick={(e) => e.stopPropagation()}
      >
        <header className="vf-modal-card__header">
          <h2 id="export-workspace-title" className="vf-modal-card__title">
            Export workspace to Markdown
          </h2>
        </header>
        <div className="vf-modal-card__body">
          <p style={{ fontSize: 13, color: "var(--color-text-secondary)" }}>
            Obsidian-compatible folder with Spaces, notes, captures, tags, and highlights. Corpus text is not
            re-exported.
          </p>
          <Label htmlFor="export-space">Scope</Label>
          <Select
            id="export-space"
            value={spaceId}
            onChange={(e) => {
              setSpaceId(e.target.value);
              setPreview(null);
            }}
          >
            <option value="">Entire workspace</option>
            {spaces.map((s) => (
              <option key={s.id} value={s.id}>
                {s.name}
              </option>
            ))}
          </Select>
          <label style={{ display: "flex", gap: 8, alignItems: "center", marginTop: 12 }}>
            <input
              type="checkbox"
              checked={includeDescendants}
              onChange={(e) => setIncludeDescendants(e.target.checked)}
            />
            Include descendant Spaces
          </label>
          <div className="export-preview-dl" style={{ marginTop: 16 }}>
            {preview && (
              <>
                <dl>
                  <dt>Spaces</dt>
                  <dd>{preview.space_count}</dd>
                  <dt>Notes</dt>
                  <dd>{preview.note_count}</dd>
                  <dt>Passages</dt>
                  <dd>{preview.passage_count}</dd>
                  <dt>Lexical</dt>
                  <dd>{preview.lexical_count}</dd>
                  <dt>Highlights</dt>
                  <dd>{preview.highlight_count}</dd>
                  <dt>Files (est.)</dt>
                  <dd>{preview.expected_files}</dd>
                </dl>
              </>
            )}
          </div>
          {status && (
            <p role="status" style={{ marginTop: 12, fontSize: 13 }}>
              {status}
            </p>
          )}
        </div>
        <footer className="vf-modal-card__footer">
          <Button
            variant="primary"
            size="sm"
            disabled={busy}
            onClick={async () => {
              const dest = await open({
                title: "Choose export folder",
                directory: true,
                multiple: false,
              });
              if (!dest || Array.isArray(dest)) return;
              setBusy(true);
              try {
                const p = await api.workspaceExportPreview(
                  dest,
                  spaceId || undefined,
                  includeDescendants,
                );
                setPreview(p);
                setStatus(null);
              } catch (e) {
                setStatus(String(e));
              } finally {
                setBusy(false);
              }
            }}
          >
            Choose folder & preview…
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled={!destination || busy}
            onClick={async () => {
              if (!destination) return;
              setBusy(true);
              try {
                const result = await api.workspaceExportRun(
                  destination,
                  spaceId || undefined,
                  includeDescendants,
                );
                setStatus(
                  `Exported ${result.files_written} files to ${result.destination}` +
                    (result.warnings.length ? ` (${result.warnings.length} warnings)` : ""),
                );
              } catch (e) {
                setStatus(String(e));
              } finally {
                setBusy(false);
              }
            }}
          >
            Run export
          </Button>
          <Button variant="ghost" size="sm" onClick={onClose}>
            Close
          </Button>
        </footer>
      </div>
    </div>
  );
}