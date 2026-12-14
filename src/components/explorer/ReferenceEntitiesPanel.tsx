import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type { ReferenceEntityHit, VerseRef } from "../../types";
import { Button } from "../ui";

export function ReferenceEntitiesPanel({
  verse,
  entityKind,
  title,
  onOpenEntity,
}: {
  verse: VerseRef;
  entityKind: "person" | "place";
  title: string;
  onOpenEntity: (kind: "person" | "place", entityId: string, label: string) => void;
}) {
  const [hits, setHits] = useState<ReferenceEntityHit[]>([]);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    void api
      .referenceEntitiesAtVerse(verse.osis_id, verse.chapter, verse.verse, entityKind)
      .then((rows) => {
        if (!cancelled) setHits(rows);
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [entityKind, verse.chapter, verse.osis_id, verse.verse]);

  if (busy) {
    return (
      <section className="inspector-ref-section">
        <h4>{title}</h4>
        <p className="vf-muted vf-small">Loading…</p>
      </section>
    );
  }
  if (hits.length === 0) return null;

  return (
    <section className="inspector-ref-section" aria-label={title}>
      <h4>{title}</h4>
      <ul className="entity-chip-list">
        {hits.map((h) => (
          <li key={h.entity_id}>
            <Button
              size="sm"
              variant="ghost"
              className="entity-chip"
              onClick={() => onOpenEntity(entityKind, h.entity_id, h.title)}
            >
              {h.title}
            </Button>
          </li>
        ))}
      </ul>
    </section>
  );
}