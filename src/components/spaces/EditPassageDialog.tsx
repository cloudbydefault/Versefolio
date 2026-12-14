import { useEffect, useState } from "react";
import type { SpaceItemDetail, VerseRef } from "../../types";
import { formatPassageRef } from "../../lib/passageRef";
import { mergeVerseRefLists } from "../../lib/passageVerses";
import { Button } from "../ui";

export function EditPassageDialog({
  item,
  pendingAdd,
  bookName,
  onClose,
  onSave,
}: {
  item: SpaceItemDetail;
  pendingAdd: VerseRef[];
  bookName?: string;
  onClose: () => void;
  onSave: (refs: VerseRef[]) => void | Promise<void>;
}) {
  const [refs, setRefs] = useState<VerseRef[]>([]);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const base = item.verses.map((v) => ({
      edition_id: v.edition_id,
      osis_id: v.osis_id,
      chapter: v.chapter,
      verse: v.verse,
    }));
    setRefs(pendingAdd.length ? mergeVerseRefLists(base, pendingAdd) : base);
  }, [item, pendingAdd]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const removeVerse = (verse: number) => {
    setRefs((prev) => prev.filter((r) => r.verse !== verse));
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
      <div className="vf-modal-card" role="dialog" aria-modal="true" onClick={(e) => e.stopPropagation()}>
        <h2>Edit passage</h2>
        <p>
          Reference: <strong>{formatPassageRef(refs, bookName)}</strong>
        </p>
        <ul className="edit-passage-verses">
          {refs.map((r) => (
            <li key={r.verse}>
              <span>
                {r.chapter}:{r.verse}
              </span>
              <Button variant="ghost" size="sm" onClick={() => removeVerse(r.verse)}>
                Remove
              </Button>
            </li>
          ))}
        </ul>
        {refs.length === 0 && (
          <p className="vf-error">A passage must include at least one verse.</p>
        )}
        <div style={{ display: "flex", gap: 8, marginTop: 16, justifyContent: "flex-end" }}>
          <Button variant="ghost" disabled={busy} onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            disabled={busy || refs.length === 0}
            onClick={() => {
              setBusy(true);
              void Promise.resolve(onSave(refs)).finally(() => setBusy(false));
            }}
          >
            Save
          </Button>
        </div>
      </div>
    </div>
  );
}