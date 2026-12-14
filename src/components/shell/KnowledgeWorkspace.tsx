import { useEffect, useState } from "react";
import { api } from "../../api/client";
import { highlightLatinText } from "../../lib/highlight";
import {
  formatKnowledgeRefLabel,
  formatKnowledgeSnippet,
  titleWithoutRedundantBreadcrumb,
} from "../../lib/knowledgeSnippet";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import type { KnowledgeSearchHit, SpaceSummary } from "../../types";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { Button, Input, Select } from "../ui";

type App = ReturnType<typeof useVersefolioApp>;

const DOC_TYPES = [
  { id: "", label: "All types" },
  { id: "note", label: "Notes" },
  { id: "space", label: "Spaces" },
  { id: "passage", label: "Passages" },
  { id: "lexical", label: "Lexical" },
  { id: "highlight", label: "Highlights" },
];

export function KnowledgeWorkspace({
  app,
  tabs,
}: {
  app: App;
  tabs: ResearchTabsApi;
}) {
  const initial = tabs.knowledgeStateRef.current;
  const [query, setQuery] = useState(initial.query);
  const [docType, setDocType] = useState(initial.docTypes[0] ?? "");
  const [sort, setSort] = useState<"relevance" | "modified">(initial.sort);
  const [spaceId, setSpaceId] = useState(initial.spaceId ?? "");
  const [hits, setHits] = useState<KnowledgeSearchHit[]>([]);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    tabs.registerKnowledgeState({
      query,
      docTypes: docType ? [docType] : [],
      sort,
      spaceId: spaceId || null,
    });
  }, [docType, query, sort, spaceId, tabs]);

  const runSearch = async () => {
    const q = query.trim();
    if (!q) {
      setHits([]);
      return;
    }
    setBusy(true);
    try {
      const rows = await api.knowledgeSearch(q, {
        spaceId: spaceId || undefined,
        docTypes: docType ? [docType] : undefined,
        sort,
        limit: 80,
      });
      setHits(rows);
    } catch (e) {
      app.setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const openHit = async (hit: KnowledgeSearchHit) => {
    if (hit.space_id) {
      await tabs.openSpaceTab(hit.space_id);
      if (hit.item_id) {
        const items = await api.spacesItems(hit.space_id);
        const item = items.find((i) => i.id === hit.item_id);
        if (item?.item_kind === "note") {
          await app.openNoteForEdit(hit.item_id);
        } else if (item) {
          app.setInspector({ type: "item", item });
        }
      }
    }
  };

  return (
    <div className="knowledge-workspace">
      <form
        className="knowledge-workspace__search"
        onSubmit={(e) => {
          e.preventDefault();
          void runSearch();
        }}
      >
        <div className="knowledge-workspace__query-row">
          <Input
            type="search"
            className="knowledge-workspace__query"
            placeholder="Search notes, tags, captures, highlights…"
            aria-label="Knowledge search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          <Button variant="primary" type="submit" disabled={busy}>
            {busy ? "Searching…" : "Search"}
          </Button>
        </div>
        <div className="knowledge-workspace__filters">
          <Select
            aria-label="Item type filter"
            value={docType}
            onChange={(e) => setDocType(e.target.value)}
          >
            {DOC_TYPES.map((t) => (
              <option key={t.id || "all"} value={t.id}>
                {t.label}
              </option>
            ))}
          </Select>
          <Select
            aria-label="Space filter"
            value={spaceId}
            onChange={(e) => setSpaceId(e.target.value)}
          >
            <option value="">All spaces</option>
            {app.spaces.map((s: SpaceSummary) => (
              <option key={s.id} value={s.id}>
                {s.name}
              </option>
            ))}
          </Select>
          <Select
            aria-label="Sort order"
            value={sort}
            onChange={(e) => setSort(e.target.value as "relevance" | "modified")}
          >
            <option value="relevance">Relevance</option>
            <option value="modified">Recently updated</option>
          </Select>
        </div>
      </form>

      {!query.trim() && hits.length === 0 && (
        <div className="vf-empty">
          <p className="vf-empty__title">Search your knowledge</p>
          <p>Find notes, passage captures, lexical entries, highlights, and reference profiles in your Spaces.</p>
        </div>
      )}

      {hits.length === 0 && query.trim() ? (
        <div className="vf-empty">
          <p className="vf-empty__title">No knowledge matches</p>
          <p>Try another phrase, tag, or passage reference.</p>
        </div>
      ) : (
        <ul className="knowledge-hits">
          {hits.map((hit) => {
            const title = titleWithoutRedundantBreadcrumb(hit.title);
            const refLabel = formatKnowledgeRefLabel(hit.ref_label, title);
            const preview = formatKnowledgeSnippet(hit.snippet);
            return (
              <li key={hit.doc_key}>
                <button type="button" className="knowledge-hit" onClick={() => void openHit(hit)}>
                  <div className="knowledge-hit__meta">
                    <span className="vf-badge">{hit.doc_type}</span>
                    {refLabel && <span className="vf-muted">{refLabel}</span>}
                  </div>
                  <strong>{title}</strong>
                  <p className="knowledge-hit__snippet">
                    {highlightLatinText(preview, query)}
                  </p>
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}