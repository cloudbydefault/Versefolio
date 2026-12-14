import { useState } from "react";
import { api } from "../../api/client";
import { filterReferenceSearchHits } from "../../lib/explorerSearch";
import type { ReferenceSearchHit } from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { Button, Input } from "../ui";

type App = ReturnType<typeof useVersefolioApp>;

const KIND_FILTERS = [
  { id: "", label: "All" },
  { id: "person", label: "People" },
  { id: "place", label: "Places" },
  { id: "event", label: "Events" },
];

export function ExplorerSearchView({
  app,
  tabs,
  initialQuery = "",
}: {
  app: App;
  tabs: ResearchTabsApi;
  initialQuery?: string;
}) {
  const [query, setQuery] = useState(initialQuery);
  const [kind, setKind] = useState("");
  const [hits, setHits] = useState<ReferenceSearchHit[]>([]);
  const [busy, setBusy] = useState(false);

  const run = async () => {
    const q = query.trim();
    if (!q) {
      setHits([]);
      return;
    }
    setBusy(true);
    try {
      const kinds = kind ? [kind] : undefined;
      const rows = await api.referenceExplorerSearch(q, kinds, 50);
      setHits(filterReferenceSearchHits(rows, kinds));
    } catch (e) {
      app.setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const openHit = (hit: ReferenceSearchHit) => {
    if (hit.entity_kind === "person") void tabs.openPersonTab(hit.entity_id, hit.title);
    else if (hit.entity_kind === "place") void tabs.openPlaceTab(hit.entity_id, hit.title);
    else if (hit.entity_kind === "event") void tabs.openEventTab(hit.entity_id, hit.title);
  };

  return (
    <div className="explorer-search">
      <form
        className="explorer-search__bar"
        onSubmit={(e) => {
          e.preventDefault();
          void run();
        }}
      >
        <Input
          type="search"
          placeholder="Search people, places, events…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          aria-label="Bible Explorer search"
        />
        <div className="explorer-subnav explorer-subnav--compact">
          {KIND_FILTERS.map((f) => (
            <Button
              key={f.id || "all"}
              size="sm"
              type="button"
              variant={kind === f.id ? "primary" : "ghost"}
              onClick={() => setKind(f.id)}
            >
              {f.label}
            </Button>
          ))}
        </div>
        <Button type="submit" variant="primary" disabled={busy}>
          {busy ? "Searching…" : "Search"}
        </Button>
      </form>
      <ul className="knowledge-hits">
        {hits.map((h) => (
          <li key={`${h.entity_kind}-${h.entity_id}`}>
            <button type="button" className="knowledge-hit" onClick={() => openHit(h)}>
              {hitMeta(h.entity_kind, h.title)}
              {h.snippet && <p className="knowledge-hit__snippet">{h.snippet}</p>}
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

function hitMeta(kind: string, title: string) {
  return (
    <div className="knowledge-hit__meta">
      <span className="vf-badge vf-badge--match">{kind}</span>
      <strong>{title}</strong>
    </div>
  );
}