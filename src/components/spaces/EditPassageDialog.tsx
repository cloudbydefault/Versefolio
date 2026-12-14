import { useEffect, useMemo, useState } from "react";
import type { SpaceItemDetail, VerseDetail, VerseRef } from "../../types";
import { formatPassageRef } from "../../lib/passageRef";
import { ModalFrame } from "../ui/ModalFrame";
import { Button } from "../ui";

export function EditPassageDialog({
  item,
  chapterVerses,
  pendingAdd,
  bookName,
  onClose,
  onSave,
}: {
  item: SpaceItemDetail;
  chapterVerses: VerseDetail[];
  pendingAdd: VerseRef[];
  bookName?: string;
  onClose: () => void;
  onSave: (refs: VerseRef[]) => void | Promise<void>;
}) {
  const edition = item.edition_id;
  const anchor = item.verses[0];
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const base = new Set(item.verses.map((v) => v.verse));
    for (const r of pendingAdd) {
      if (r.osis_id === anchor?.osis_id && r.chapter === anchor?.chapter) {
        base.add(r.verse);
      }
    }
    setSelected(base);
  }, [item, pendingAdd, anchor?.osis_id, anchor?.chapter]);

  const refs = useMemo((): VerseRef[] => {
    if (!anchor) return [];
    return [...selected]
      .sort((a, b) => a - b)
      .map((verse) => ({
        edition_id: edition,
        osis_id: anchor.osis_id,
        chapter: anchor.chapter,
        verse,
      }));
  }, [selected, edition, anchor]);

  const verseNumbers = useMemo(() => {
    if (chapterVerses.length > 0) {
      return chapterVerses.map((v) => v.verse);
    }
    const max = Math.max(...item.verses.map((v) => v.verse), ...pendingAdd.map((r) => r.verse), 1);
    return Array.from({ length: max }, (_, i) => i + 1);
  }, [chapterVerses, item.verses, pendingAdd]);

  const toggle = (verse: number) => {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(verse)) next.delete(verse);
      else next.add(verse);
      return next;
    });
  };

  const label = bookName ?? anchor?.book_name ?? anchor?.osis_id ?? "";

  return (
    <ModalFrame
      title="Edit passage"
      titleId="edit-passage-title"
      className="vf-modal-card--wide"
      onClose={onClose}
      footer={
        <>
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
        </>
      }
    >
      <p className="edit-passage-meta">
        {label} {anchor?.chapter} · {edition} · {refs.length} verse{refs.length === 1 ? "" : "s"} selected
      </p>
      <p>
        Result: <strong>{formatPassageRef(refs, label)}</strong>
      </p>
      <p className="vf-muted" style={{ fontSize: 12 }}>
        Click a verse to include or exclude it. Gaps are preserved.
      </p>
      <div className="edit-passage-grid" role="group" aria-label="Chapter verses">
        {verseNumbers.map((n) => (
          <button
            key={n}
            type="button"
            className={`edit-passage-verse ${selected.has(n) ? "edit-passage-verse--selected" : ""}`}
            aria-pressed={selected.has(n)}
            onClick={() => toggle(n)}
          >
            {n}
          </button>
        ))}
      </div>
      {refs.length === 0 && (
        <p className="vf-error" role="alert">
          A passage must include at least one verse.
        </p>
      )}
    </ModalFrame>
  );
}