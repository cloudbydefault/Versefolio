import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { HIGHLIGHT_COLORS, type VerseHighlight } from "../../types";
import { Button, Input, Select } from "../ui";

type App = ReturnType<typeof useVersefolioApp>;

export function HighlightsWorkspace({
  app,
  tabs,
}: {
  app: App;
  tabs: ResearchTabsApi;
}) {
  const initial = tabs.highlightsStateRef.current;
  const [colorFilter, setColorFilter] = useState(initial.colorFilter);
  const [query, setQuery] = useState(initial.query);
  const [rows, setRows] = useState<VerseHighlight[]>([]);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    tabs.registerHighlightsState({ colorFilter, query });
  }, [colorFilter, query, tabs]);

  const load = async () => {
    setBusy(true);
    try {
      const list = await api.highlightsList(undefined, colorFilter || undefined, 300);
      const q = query.trim().toLowerCase();
      setRows(
        q
          ? list.filter((h) => `${h.osis_id} ${h.chapter}:${h.verse}`.toLowerCase().includes(q))
          : list,
      );
    } catch (e) {
      app.setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    void load();
  }, [colorFilter]);

  return (
    <div className="highlights-workspace">
      <HighlightsToolbar
        colorFilter={colorFilter}
        query={query}
        busy={busy}
        onColor={setColorFilter}
        onQuery={setQuery}
        onRefresh={() => void load()}
      />
      {rows.length === 0 ? (
        <div className="vf-empty">
          <p className="vf-empty__title">No highlights</p>
          <p>Select verses in Scripture and use Highlight in the selection toolbar.</p>
        </div>
      ) : (
        <ul className="highlights-list">
          {rows.map((h) => (
            <li key={h.id} className={`highlights-list__item highlight--${h.color}`}>
              <span className={`highlight-swatch highlight-swatch--${h.color}`} aria-hidden />
              <div>
                <strong>
                  {h.osis_id} {h.chapter}:{h.verse}
                </strong>
                <span className="vf-muted" style={{ marginLeft: 8 }}>
                  {h.edition_id}
                </span>
                <p className="vf-muted" style={{ fontSize: 12, margin: "4px 0 0" }}>
                  {new Date(h.updated_at).toLocaleDateString()}
                </p>
              </div>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => {
                  void (async () => {
                    await tabs.openOrActivate("scripture", {
                      scripture: {
                        editionId: h.edition_id,
                        osisId: h.osis_id,
                        chapter: h.chapter,
                      },
                    });
                    await app.navigateTo(h.osis_id, h.chapter, h.verse, h.edition_id);
                  })();
                }}
              >
                Open
              </Button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function HighlightsToolbar({
  colorFilter,
  query,
  busy,
  onColor,
  onQuery,
  onRefresh,
}: {
  colorFilter: string;
  query: string;
  busy: boolean;
  onColor: (v: string) => void;
  onQuery: (v: string) => void;
  onRefresh: () => void;
}) {
  return (
    <div className="highlights-workspace__toolbar">
      <Select aria-label="Color filter" value={colorFilter} onChange={(e) => onColor(e.target.value)}>
        <option value="">All colors</option>
        {HIGHLIGHT_COLORS.map((c) => (
          <option key={c} value={c}>
            {c}
          </option>
        ))}
      </Select>
      <Input
        type="search"
        placeholder="Filter by reference…"
        aria-label="Filter highlights"
        value={query}
        onChange={(e) => onQuery(e.target.value)}
      />
      <Button variant="primary" size="sm" disabled={busy} onClick={onRefresh}>
        {busy ? "Loading…" : "Apply"}
      </Button>
    </div>
  );
}