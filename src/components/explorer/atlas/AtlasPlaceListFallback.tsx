import type { ReferencePlaceMapPoint } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { MapPlacePanel } from "./MapPlacePanel";

type App = ReturnType<typeof useVersefolioApp>;

export function AtlasPlaceListFallback({
  places,
  search,
  onSearchChange,
  selectedId,
  onSelectPlace,
  studyPlaceIds,
  errorMessage,
  tabs,
  app,
}: {
  places: ReferencePlaceMapPoint[];
  search: string;
  onSearchChange: (q: string) => void;
  selectedId: string | null;
  onSelectPlace: (id: string | null) => void;
  studyPlaceIds: Set<string>;
  errorMessage?: string;
  tabs: ResearchTabsApi;
  app?: App;
}) {
  const q = search.trim().toLowerCase();
  const filtered = q
    ? places.filter((p) => p.display_name.toLowerCase().includes(q))
    : places.slice(0, 200);

  return (
    <div className="biblical-atlas biblical-atlas--fallback" role="region" aria-label="Biblical places list">
      {errorMessage && (
        <p className="biblical-atlas__error vf-small" role="alert">
          {errorMessage} You can still browse places below.
        </p>
      )}
      <p className="vf-muted vf-small">
        Offline place index (map unavailable). Select a location for Scripture references and study
        actions.
      </p>
      <input
        type="search"
        className="biblical-atlas__search vf-input"
        placeholder="Search biblical places…"
        value={search}
        onChange={(e) => onSearchChange(e.target.value)}
        aria-label="Search places"
      />
      <ul className="biblical-atlas__place-list">
        {filtered.map((p) => {
          const uncertain = p.confidence != null && p.confidence < 0.5;
          const isStudy = studyPlaceIds.has(p.id);
          return (
            <li key={p.id}>
              <button
                type="button"
                className={`biblical-atlas__place-row${p.id === selectedId ? " biblical-atlas__place-row--selected" : ""}`}
                onClick={() => onSelectPlace(p.id)}
              >
                <span className="biblical-atlas__place-name">{p.display_name}</span>
                {uncertain && <span className="vf-muted"> · uncertain</span>}
                {isStudy && <span className="biblical-atlas__study-tag">Study</span>}
              </button>
            </li>
          );
        })}
      </ul>
      {selectedId && app && (
        <MapPlacePanel
          placeId={selectedId}
          app={app}
          tabs={tabs}
          onClose={() => onSelectPlace(null)}
          onFit={() => {}}
        />
      )}
    </div>
  );
}