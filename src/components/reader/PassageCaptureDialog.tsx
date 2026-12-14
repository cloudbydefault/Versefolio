import { useEffect, useState } from "react";
import type { SpaceItemDetail } from "../../types";
import type { VerseRef } from "../../types";
import { formatPassageRef, refsFromPassageItem } from "../../lib/passageRef";
import { mergeVerseRefLists } from "../../lib/passageVerses";
import { ModalFrame } from "../ui/ModalFrame";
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

  const target = candidates.find((c) => c.id === targetId) ?? candidates[0];
  const existingRefs = target ? refsFromPassageItem(target) : [];
  const resultRefs = target ? mergeVerseRefLists(existingRefs, adding) : adding;
  const existingLabel = target ? formatPassageRef(existingRefs, bookName) : "";
  const resultLabel = formatPassageRef(resultRefs, bookName);

  const run = (fn: () => void | Promise<void>) => {
    setBusy(true);
    void Promise.resolve(fn()).finally(() => setBusy(false));
  };

  return (
    <ModalFrame
      title={`Add to ${spaceName}`}
      titleId="passage-capture-title"
      className="vf-modal-card--wide"
      onClose={onClose}
      footer={
        <>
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
        </>
      }
    >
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
          <dd>{formatPassageRef(adding, bookName)}</dd>
        </div>
        <div>
          <dt>Result</dt>
          <dd>
            <strong>{resultLabel}</strong>
          </dd>
        </div>
      </dl>
    </ModalFrame>
  );
}