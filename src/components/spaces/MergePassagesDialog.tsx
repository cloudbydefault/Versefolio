import { useState } from "react";
import type { SpaceItemDetail } from "../../types";
import { passageItemLabel, previewMergedRef } from "../../lib/passageRef";
import { Button } from "../ui";

export function MergePassagesDialog({
  items,
  onClose,
  onConfirm,
}: {
  items: SpaceItemDetail[];
  onClose: () => void;
  onConfirm: (primaryId: string) => void | Promise<void>;
}) {
  const [primaryId, setPrimaryId] = useState(items[0]?.id ?? "");
  const [busy, setBusy] = useState(false);
  const verseCount = items.reduce((n, i) => n + i.verses.length, 0);
  const tags = [...new Set(items.flatMap((i) => i.tags))];
  const notes = items.map((i) => i.note?.trim()).filter(Boolean);

  return (
    <div
      className="vf-modal-backdrop"
      role="presentation"
      style={{
        position: "fixed",
        inset: 0,
        background: "rgba(0,0,0,0.35)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        zIndex: 320,
      }}
      onClick={onClose}
    >
      <div className="vf-modal-card" role="dialog" aria-modal="true" onClick={(e) => e.stopPropagation()}>
        <h2>Merge passages</h2>
        <p className="vf-muted">Combined reference (gaps preserved):</p>
        <p>
          <strong>{previewMergedRef(items)}</strong> — {verseCount} unique verses
        </p>
        <ul className="merge-passages-list">
          {items.map((i) => (
            <li key={i.id}>{passageItemLabel(i)}</li>
          ))}
        </ul>
        {tags.length > 0 && <p>Tags preserved: {tags.join(", ")}</p>}
        {notes.length > 0 && <p>Notes from all captures will be kept and combined on the primary passage.</p>}
        <label className="vf-label" htmlFor="merge-primary">
          Primary capture (keeps id &amp; position)
        </label>
        <select
          id="merge-primary"
          className="vf-input"
          value={primaryId}
          onChange={(e) => setPrimaryId(e.target.value)}
        >
          {items.map((i) => (
            <option key={i.id} value={i.id}>
              {passageItemLabel(i)}
            </option>
          ))}
        </select>
        <div style={{ display: "flex", gap: 8, marginTop: 16, justifyContent: "flex-end" }}>
          <Button variant="ghost" disabled={busy} onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            disabled={busy || !primaryId}
            onClick={() => {
              setBusy(true);
              void Promise.resolve(onConfirm(primaryId)).finally(() => setBusy(false));
            }}
          >
            Merge
          </Button>
        </div>
      </div>
    </div>
  );
}