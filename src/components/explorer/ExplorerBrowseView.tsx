import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type { ReferenceSearchHit } from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import { Button, Input } from "../ui";

export function ExplorerPeopleView({ tabs }: { tabs: ResearchTabsApi }) {
  return (
    <ExplorerBrowseView
      entityKind="person"
      title="People"
      placeholder="Filter people…"
      tabs={tabs}
      onOpen={(id, title) => void tabs.openPersonTab(id, title)}
    />
  );
}

export function ExplorerPlacesView({ tabs }: { tabs: ResearchTabsApi }) {
  return (
    <ExplorerBrowseView
      entityKind="place"
      title="Places"
      placeholder="Filter places…"
      tabs={tabs}
      onOpen={(id, title) => void tabs.openPlaceTab(id, title)}
    />
  );
}

function ExplorerBrowseView({
  entityKind,
  title,
  placeholder,
  tabs,
  onOpen,
}: {
  entityKind: "person" | "place";
  title: string;
  placeholder: string;
  tabs: ResearchTabsApi;
  onOpen: (id: string, label: string) => void;
}) {
  const [filter, setFilter] = useState("");
  const [hits, setHits] = useState<ReferenceSearchHit[]>([]);
  const [busy, setBusy] = useState(true);

  useEffect(() => {
    setBusy(true);
    const t = window.setTimeout(() => {
      void api
        .referenceEntityBrowse(entityKind, filter.trim() || undefined, 80)
        .then(setHits)
        .finally(() => setBusy(false));
    }, filter ? 200 : 0);
    return () => window.clearTimeout(t);
  }, [entityKind, filter]);

  return (
    <div className="explorer-browse">
      <header className="explorer-browse__head">
        <h2>{title}</h2>
        <Input
          type="search"
          placeholder={placeholder}
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          aria-label={`${title} filter`}
        />
      </header>
      {busy && <p className="vf-muted">Loading…</p>}
      <ul className="knowledge-hits">
        {hits.map((h) => (
          <li key={h.entity_id}>
            <button type="button" className="knowledge-hit" onClick={() => onOpen(h.entity_id, h.title)}>
              <strong>{h.title}</strong>
            </button>
          </li>
        ))}
      </ul>
      {!busy && hits.length === 0 && (
        <p className="vf-muted">No matches in the reference corpus.</p>
      )}
      {entityKind === "place" && (
        <Button size="sm" variant="ghost" onClick={() => void tabs.openMapTab(null)}>
          Open full map
        </Button>
      )}
    </div>
  );
}