import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type { KnowledgeObjectPick, SpaceNoteRef } from "../../types";
import { ModalFrame } from "../ui/ModalFrame";
import { Button, Input } from "../ui";

export function InsertResearchLinkDialog({
  open,
  onClose,
  onInsert,
}: {
  open: boolean;
  onClose: () => void;
  onInsert: (markdown: string, ref?: SpaceNoteRef) => void;
}) {
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<KnowledgeObjectPick[]>([]);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!open) return;
    setQuery("");
    setHits([]);
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const q = query.trim();
    if (q.length < 2) {
      setHits([]);
      return;
    }
    const t = window.setTimeout(() => {
      setBusy(true);
      void api
        .knowledgePickObjects(q, 24)
        .then(setHits)
        .finally(() => setBusy(false));
    }, 250);
    return () => window.clearTimeout(t);
  }, [open, query]);

  const pick = (hit: KnowledgeObjectPick) => {
    const label = hit.title.replace(/\[/g, "(").replace(/\]/g, ")");
    let uri = "";
    let ref: SpaceNoteRef | undefined;
    if (hit.object_kind === "space" && hit.space_id) {
      uri = `vf:space/${hit.space_id}`;
    } else if (hit.item_id) {
      uri = `vf:item/${hit.item_id}`;
      ref = { ref_kind: "linked_item", linked_item_id: hit.item_id };
    } else if (hit.object_kind === "highlight") {
      uri = `vf:${hit.doc_key}`;
    } else {
      uri = `vf:${hit.doc_key}`;
    }
    onInsert(`[${label}](${uri})`, ref);
    onClose();
  };

  if (!open) return null;

  return (
    <ModalFrame title="Insert research link" onClose={onClose}>
      <Input
        autoFocus
        placeholder="Search notes, passages, Spaces…"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        aria-label="Search research objects"
      />
      <div className="vf-link-pick-list" role="listbox" style={{ marginTop: 12, maxHeight: 280, overflow: "auto" }}>
        {busy && <p className="vf-muted">Searching…</p>}
        {!busy && query.trim().length >= 2 && hits.length === 0 && (
          <p className="vf-muted">No matches.</p>
        )}
        {hits.map((h) => (
          <button
            key={h.doc_key}
            type="button"
            className="vf-link-pick-row"
            onClick={() => pick(h)}
            role="option"
          >
            <span className="vf-link-pick-kind">{h.object_kind}</span>
            <span>{h.title}</span>
          </button>
        ))}
      </div>
      <div style={{ marginTop: 16, display: "flex", justifyContent: "flex-end", gap: 8 }}>
        <Button variant="ghost" onClick={onClose}>
          Cancel
        </Button>
      </div>
    </ModalFrame>
  );
}