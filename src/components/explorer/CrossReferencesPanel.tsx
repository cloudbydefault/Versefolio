import { useEffect, useMemo, useState } from "react";
import { api } from "../../api/client";
import { mergeCrossReferencePages, sortCrossReferenceHits, type CrossRefSort } from "../../lib/crossReferences";
import type { CrossReferenceHit, VerseRef } from "../../types";
import { Button } from "../ui";

export function CrossReferencesPanel({
  verse,
  editionId,
  onOpenVerse,
}: {
  verse: VerseRef;
  editionId: string;
  onOpenVerse: (osisId: string, chapter: number, verse: number) => void;
}) {
  const [sort, setSort] = useState<CrossRefSort>("votes");
  const [outgoing, setOutgoing] = useState<CrossReferenceHit[]>([]);
  const [incoming, setIncoming] = useState<CrossReferenceHit[]>([]);
  const [total, setTotal] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setBusy(true);
    setError(null);
    void (async () => {
      try {
        const page = await api.referenceCrossReferences(
          verse.osis_id,
          verse.chapter,
          verse.verse,
          editionId,
          { sort, limit: 40 },
        );
        const inc = await api.referenceCrossReferencesIncoming(
          verse.osis_id,
          verse.chapter,
          verse.verse,
          12,
        );
        if (cancelled) return;
        setOutgoing(page.hits);
        setTotal(page.total);
        setIncoming(inc);
      } catch (e) {
        if (!cancelled) setError(String(e));
      } finally {
        if (!cancelled) setBusy(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [editionId, sort, verse.chapter, verse.osis_id, verse.verse]);

  const hits = useMemo(() => {
    const merged = mergeCrossReferencePages(outgoing, incoming);
    return sortCrossReferenceHits(merged, sort).slice(0, 48);
  }, [incoming, outgoing, sort]);

  return (
    <section
      id="inspector-cross-references"
      className="inspector-ref-section"
      aria-label="Cross-references"
    >
      <div className="inspector-ref-section__head">
        <h4>Cross-references</h4>
        <div className="explorer-subnav explorer-subnav--compact">
          <Button
            size="sm"
            variant={sort === "votes" ? "primary" : "ghost"}
            onClick={() => setSort("votes")}
          >
            Weight
          </Button>
          <Button
            size="sm"
            variant={sort === "canonical" ? "primary" : "ghost"}
            onClick={() => setSort("canonical")}
          >
            Canon
          </Button>
        </div>
      </div>
      {busy && <p className="vf-muted vf-small">Loading…</p>}
      {error && <p className="vf-small" style={{ color: "var(--color-danger)" }}>{error}</p>}
      {!busy && !error && hits.length === 0 && (
        <p className="vf-muted vf-small">No cross-references for this verse.</p>
      )}
      <ul className="xref-list">
        {hits.map((h) => (
          <li key={`${h.direction}-${h.osis_id}-${h.chapter}-${h.verse}`}>
            <button
              type="button"
              className="xref-list__btn"
              onClick={() => onOpenVerse(h.osis_id, h.chapter, h.verse)}
            >
              <span className="xref-list__ref">
                {h.osis_id} {h.chapter}:{h.verse}
                {h.verse_end > h.verse ? `–${h.verse_end}` : ""}
              </span>
              {h.votes > 0 && <span className="vf-badge">{h.votes}</span>}
            </button>
            {h.display_text && (
              <p className="xref-list__text scripture-block">{h.display_text.slice(0, 140)}{h.display_text.length > 140 ? "…" : ""}</p>
            )}
          </li>
        ))}
      </ul>
      {total > outgoing.length && (
        <p className="vf-muted vf-small">{total} outgoing links in corpus</p>
      )}
    </section>
  );
}