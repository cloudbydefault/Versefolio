import { useCallback, useEffect, useState } from "react";
import { api } from "../../api/client";
import type { LexiconEntry, LexiconOccurrence } from "../../types";
import { Button, Input } from "../ui";

export function LexiconWorkspace({
  initialQuery = "",
  initialSelectedStrong = null,
  onSessionChange,
  onOpenOccurrence,
  onAddToSpace,
}: {
  initialQuery?: string;
  initialSelectedStrong?: string | null;
  onSessionChange?: (state: { query: string; selectedStrong: string | null }) => void;
  onOpenOccurrence?: (editionId: string, osisId: string, chapter: number, verse: number) => void;
  onAddToSpace?: (strong: string, lemma?: string, language?: string, label?: string) => void;
}) {
  const [query, setQuery] = useState(initialQuery);
  const [entries, setEntries] = useState<LexiconEntry[]>([]);
  const [selected, setSelected] = useState<LexiconEntry | null>(null);
  const [occurrences, setOccurrences] = useState<LexiconOccurrence[]>([]);
  const [hits, setHits] = useState<
    { edition_id: string; osis_id: string; chapter: number; verse: number; surface_text: string }[]
  >([]);
  const [busy, setBusy] = useState(false);

  const runSearch = useCallback(async () => {
    const q = query.trim();
    if (!q) return;
    setBusy(true);
    try {
      if (/^[HG]\d+/i.test(q)) {
        const one = await api.lexiconLookup(q);
        setEntries(one ? [one] : []);
        setSelected(one);
      } else {
        const list = await api.lexiconSearch(q, undefined, 40);
        setEntries(list);
        setSelected(list[0] ?? null);
      }
    } finally {
      setBusy(false);
    }
  }, [query]);

  useEffect(() => {
    if (!selected) {
      setOccurrences([]);
      setHits([]);
      return;
    }
    void api.lexiconOccurrences(selected.strong_extended).then(setOccurrences);
    void api.searchStrong(selected.strong_classical || selected.strong_extended, undefined, 0, 24).then(
      (rows) =>
        setHits(
          rows.map((r) => ({
            edition_id: r.edition_id,
            osis_id: r.osis_id,
            chapter: r.chapter,
            verse: r.verse,
            surface_text: r.surface_text,
          })),
        ),
    );
  }, [selected]);

  useEffect(() => {
    onSessionChange?.({
      query,
      selectedStrong: selected?.strong_extended ?? null,
    });
  }, [onSessionChange, query, selected]);

  useEffect(() => {
    if (!initialSelectedStrong) return;
    void (async () => {
      const one = await api.lexiconLookup(initialSelectedStrong);
      if (one) {
        setEntries([one]);
        setSelected(one);
        setQuery(initialSelectedStrong);
      }
    })();
  }, [initialSelectedStrong]);

  return (
    <div className="lexicon-workspace">
      <div className="search-primary">
        <Input
          aria-label="Lexicon search"
          placeholder="H7225, G26, ἀγάπη, בראשית…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") void runSearch();
          }}
        />
        <Button variant="primary" onClick={() => void runSearch()} disabled={busy}>
          {busy ? "Searching…" : "Lookup"}
        </Button>
      </div>
      <div className="lexicon-layout">
        <ul className="lexicon-results">
          {entries.map((e) => (
            <li key={e.strong_extended}>
              <button
                type="button"
                className={selected?.strong_extended === e.strong_extended ? "is-active" : ""}
                onClick={() => setSelected(e)}
              >
                <span className="vf-mono">{e.strong_extended}</span> {e.lemma}
                <span className="vf-muted"> — {e.gloss_brief}</span>
              </button>
            </li>
          ))}
        </ul>
        {selected && (
          <article className="lexicon-detail">
            <header>
              <h2 dir={selected.language === "heb" || selected.language === "arc" ? "rtl" : "ltr"}>
                {selected.lemma}
              </h2>
              <p className="vf-mono">
                {selected.strong_extended} · {selected.transliteration} · {selected.pos}
              </p>
              <p>{selected.gloss_brief}</p>
              <p className="vf-muted" style={{ fontSize: "0.85rem" }}>
                {selected.source_dataset} (CC BY 4.0, STEP Bible)
              </p>
              {onAddToSpace && (
                <Button
                  variant="ghost"
                  size="sm"
                  style={{ marginTop: 8 }}
                  onClick={() =>
                    onAddToSpace(
                      selected.strong_extended,
                      selected.lemma,
                      selected.language,
                      `${selected.strong_extended} ${selected.lemma}`,
                    )
                  }
                >
                  Add to Space
                </Button>
              )}
            </header>
            <div
              className="lexicon-definition"
              dangerouslySetInnerHTML={{ __html: selected.definition.replace(/<br>/gi, "<br />") }}
            />
            {occurrences.length > 0 && (
              <section>
                <h3>Occurrences</h3>
                <ul>
                  {occurrences.map((o) => (
                    <li key={o.edition_id}>
                      {o.edition_id}: {o.word_count} words in {o.verse_count} verses
                    </li>
                  ))}
                </ul>
              </section>
            )}
            {hits.length > 0 && (
              <section>
                <h3>Sample hits</h3>
                <ul>
                  {hits.map((h) => (
                    <li key={`${h.edition_id}-${h.osis_id}-${h.chapter}-${h.verse}`}>
                      <button
                        type="button"
                        onClick={() => onOpenOccurrence?.(h.edition_id, h.osis_id, h.chapter, h.verse)}
                      >
                        {h.osis_id} {h.chapter}:{h.verse} —{" "}
                        <span dir={h.edition_id === "TAHOT" ? "rtl" : "ltr"}>{h.surface_text}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              </section>
            )}
          </article>
        )}
      </div>
    </div>
  );
}