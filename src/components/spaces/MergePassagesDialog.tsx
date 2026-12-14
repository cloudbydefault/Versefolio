import { useState } from "react";
import type { SpaceItemDetail } from "../../types";
import { passageItemLabel, previewMergedRef } from "../../lib/passageRef";
import { ModalFrame } from "../ui/ModalFrame";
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

  return (
    <ModalFrame
      title="Merge passages"
      titleId="merge-passages-title"
      className="vf-modal-card--wide"
      onClose={onClose}
      footer={
        <>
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
        </>
      }
    >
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
      <p className="vf-muted" style={{ fontSize: 12 }}>
        Notes from all captures are combined on the primary passage.
      </p>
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
    </ModalFrame>
  );
}