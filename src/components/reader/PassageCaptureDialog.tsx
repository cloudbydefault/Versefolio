import { useEffect, useState } from "react";
import type { SpaceItemDetail } from "../../types";
import type { VerseRef } from "../../types";
import { formatPassageRef } from "../../lib/passageRef";
import { mergeVerseRefLists } from "../../lib/passageVerses";
import { refsFromPassageItem } from "../../lib/passageRef";
import { Button } from "../ui";

export function PassageCaptureDialog({
  spaceName,
  adding,
  candidates,
  bookName,
  onClose,
  onExtend,
  onSeparate,
}: {
  spaceName: string;
  adding: VerseRef[];
  candidates: SpaceItemDetail[];
  bookName?: string;
  onClose: () => void;
  onExtend: (itemId: string) => void | Promise<void>;
  onSeparate: () => void | Promise<void>;
}) {
  const [targetId, setTargetId] = useState(candidates[0]?.id ?? "");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    setTargetId(candidates[0]?.id ?? "");
  }, [candidates]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const target = candidates.find((c) => c.id === targetId) ?? candidates[0];
  const existingRefs = target ? refsFromPassageItem(target) : [];
  const resultRefs = target ? mergeVerseRefLists(existingRefs, adding) : adding;
  const addingLabel = formatPassageRef(adding, bookName);
  const existingLabel = target ? formatPassageRef(existingRefs, bookName) : "";
  const resultLabel = formatPassageRef(resultRefs, bookName);

  const run = (fn: () => void | Promise<void>) => {
    setBusy(true);
    void Promise.resolve(fn()).finally(() => setBusy(false));
  };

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
      <div
        className="vf-modal-card passage-capture-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="passage-capture-title"
        onClick={(e) => e.stopPropagation()}
        style={{
          width: 440,
          maxWidth: "92vw",
          padding: 16,
          borderRadius: 10,
          border: "1px solid var(--color-border)",
          background: "var(--color-surface)",
        }}
      >
        <h2 id="passage-capture-title">Add to {spaceName}</h2>
        <p className="vf-muted">These verses fit an existing passage in this Space.</p>
        {candidates.length > 1 && (
          <>
            <label className="vf-label" htmlFor="extend-target">
              Extend capture
            </label>
            <select
              id="extend-target"
              className="vf-input"
              value={targetId}
              disabled={busy}
              onChange={(e) => setTargetId(e.target.value)}
            >
              {candidates.map((c) => (
                <option key={c.id} value={c.id}>
                  {formatPassageRef(refsFromPassageItem(c), bookName)}
                </option>
              ))}
            </select>
          </>
        )}
        <dl className="passage-capture-dialog__preview">
          <div>
            <dt>Existing</dt>
            <dd>{existingLabel}</dd>
          </div>
          <div>
            <dt>Adding</dt>
            <dd>{addingLabel}</dd>
          </div>
          <div>
            <dt>Result</dt>
            <dd>
              <strong>{resultLabel}</strong>
            </dd>
          </div>
        </dl>
        <div className="passage-capture-dialog__actions">
          <Button variant="ghost" disabled={busy} onClick={onClose}>
            Cancel
          </Button>
          <Button variant="ghost" disabled={busy} onClick={() => run(onSeparate)}>
            Create separate passage
          </Button>
          <Button
            variant="primary"
            disabled={busy || !target}
            onClick={() => target && run(() => onExtend(target.id))}
          >
            Extend existing passage
          </Button>
        </div>
      </div>
    </div>
  );
}