import type { FeatureCollection, Geometry } from "geojson";
import { useEffect, useMemo, useState } from "react";
import { api } from "../../../api/client";
import { filterPlacesForVisibility } from "../../../lib/atlas/static/placeVisibility";
import { pointInBounds } from "../../../lib/atlas/static/projection";
import { pickViewById, pickViewForPlace } from "../../../lib/atlas/static/pickView";
import type { PlaceVisMode, StaticAtlasManifest } from "../../../lib/atlas/static/types";
import type { ReferencePlaceMapPoint } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { AtlasErrorBoundary } from "./AtlasErrorBoundary";
import { AtlasPlaceListFallback } from "./AtlasPlaceListFallback";
import { MapPlacePanel } from "./MapPlacePanel";
import { StaticAtlasViewport } from "./StaticAtlasViewport";

type App = ReturnType<typeof useVersefolioApp>;

function labelScaleForView(viewId: string): number {
  return viewId === "world" ? 1.0 : 2.4;
}

function StaticAtlasMapView({
  manifest,
  points,
  viewId,
  onViewIdChange,
  search,
  onSearchChange,
  selectedId,
  onSelectId,
  studyPlaceIds,
  showNames,
  onToggleNames,
  showUncertain,
  onToggleUncertain,
  placeVisMode,
  onPlaceVisModeChange,
  geoLayers,
  onImageError,
  tabs,
  app,
}: {
  manifest: StaticAtlasManifest;
  points: ReferencePlaceMapPoint[];
  viewId: string;
  onViewIdChange: (id: string) => void;
  search: string;
  onSearchChange: (q: string) => void;
  selectedId: string | null;
  onSelectId: (id: string | null) => void;
  studyPlaceIds: Set<string>;
  showNames: boolean;
  onToggleNames: () => void;
  showUncertain: boolean;
  onToggleUncertain: () => void;
  placeVisMode: PlaceVisMode;
  onPlaceVisModeChange: (m: PlaceVisMode) => void;
  geoLayers: { hydro: FeatureCollection<Geometry>; regions: FeatureCollection<Geometry> } | null;
  onImageError: () => void;
  tabs: ResearchTabsApi;
  app?: App;
}) {
  const views = manifest.views;
  const overviewViews = useMemo(
    () => views.filter((v) => v.tier !== "study"),
    [views],
  );
  const studyViews = useMemo(() => views.filter((v) => v.tier === "study"), [views]);
  const view = useMemo(() => pickViewById(views, viewId), [views, viewId]);
  const searchActive = search.trim().length > 0;
  const scale = labelScaleForView(view.id);

  const visiblePlaces = useMemo(() => {
    const inBounds = points.filter((p) => {
      if (!pointInBounds(p.latitude, p.longitude, view.bounds)) return false;
      if (!showUncertain && p.confidence != null && p.confidence < 0.5) return false;
      return true;
    });
    return filterPlacesForVisibility(inBounds, placeVisMode, {
      studyIds: studyPlaceIds,
      selectedId,
      searchActive,
      labelScale: scale,
    });
  }, [points, view.bounds, showUncertain, placeVisMode, studyPlaceIds, selectedId, searchActive, scale]);

  return (
    <div className="biblical-atlas">
      <p className="vf-muted vf-small biblical-atlas__hint">
        Offline Biblical Atlas — pre-rendered Natural Earth regional maps with biblical place markers.
      </p>
      <div className="biblical-atlas__toolbar">
        <input
          type="search"
          className="biblical-atlas__search vf-input"
          placeholder="Search biblical places…"
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
          aria-label="Search map places"
        />
        <label className="biblical-atlas__layer">
          <input type="checkbox" checked={showNames} onChange={onToggleNames} />
          Place names
        </label>
        <label className="biblical-atlas__layer">
          <input type="checkbox" checked={showUncertain} onChange={onToggleUncertain} />
          Uncertain
        </label>
        <fieldset className="biblical-atlas__place-mode">
          <legend className="vf-small vf-muted">Places shown</legend>
          {(
            [
              ["major", "Major"],
              ["all", "All"],
              ["study", "Current study"],
            ] as const
          ).map(([id, label]) => (
            <label key={id} className="biblical-atlas__layer">
              <input
                type="radio"
                name="place-vis"
                checked={placeVisMode === id}
                onChange={() => onPlaceVisModeChange(id)}
              />
              {label}
            </label>
          ))}
        </fieldset>
      </div>
      <div className="biblical-atlas__view-tabs" role="tablist" aria-label="Regional maps">
        {overviewViews.map((v) => (
          <button
            key={v.id}
            type="button"
            role="tab"
            aria-selected={v.id === viewId}
            className={`vf-btn vf-btn--sm ${v.id === viewId ? "vf-btn--primary" : "vf-btn--ghost"}`}
            onClick={() => onViewIdChange(v.id)}
          >
            {v.label}
          </button>
        ))}
      </div>
      {studyViews.length > 0 && (
        <div className="biblical-atlas__study-maps">
          <label className="vf-small vf-muted" htmlFor="atlas-study-select">
            Detailed study maps
          </label>
          <select
            id="atlas-study-select"
            className="vf-select"
            value={studyViews.some((v) => v.id === viewId) ? viewId : ""}
            onChange={(e) => {
              if (e.target.value) onViewIdChange(e.target.value);
            }}
          >
            <option value="">Choose…</option>
            {studyViews.map((v) => (
              <option key={v.id} value={v.id}>
                {v.label}
              </option>
            ))}
          </select>
        </div>
      )}
      <div className="biblical-atlas__body">
        <StaticAtlasViewport
          view={view}
          views={views}
          places={visiblePlaces}
          selectedId={selectedId}
          studyPlaceIds={studyPlaceIds}
          showNames={showNames}
          searchActive={searchActive}
          labelScale={scale}
          attribution={manifest.attribution}
          hydroLabels={geoLayers?.hydro ?? null}
          regionLabels={geoLayers?.regions ?? null}
          onSelect={(id) => onSelectId(id)}
          onOpenDetailedMap={onViewIdChange}
          onImageError={onImageError}
        />
        <aside className="biblical-atlas__legend" aria-label="Map legend">
          <p className="vf-small">
            <span className="atlas-legend__swatch atlas-legend__swatch--sure" /> Supported identification
          </p>
          <p className="vf-small">
            <span className="atlas-legend__swatch atlas-legend__swatch--uncertain" /> Uncertain (OpenBible)
          </p>
          <p className="vf-small">
            <span className="atlas-legend__swatch atlas-legend__swatch--study" /> Current study passage
          </p>
        </aside>
        {selectedId && app && (
          <MapPlacePanel
            placeId={selectedId}
            app={app}
            tabs={tabs}
            onClose={() => onSelectId(null)}
            onFit={() => {
              const p = points.find((x) => x.id === selectedId);
              if (p) onViewIdChange(pickViewForPlace(p, views).id);
            }}
          />
        )}
      </div>
    </div>
  );
}

export function BiblicalAtlas({
  focusPlaceId,
  tabs,
  app,
  placesOverride,
}: {
  focusPlaceId?: string | null;
  tabs: ResearchTabsApi;
  app?: App;
  placesOverride?: ReferencePlaceMapPoint[] | null;
}) {
  const [points, setPoints] = useState<ReferencePlaceMapPoint[]>(placesOverride ?? []);
  const [manifest, setManifest] = useState<StaticAtlasManifest | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [busy, setBusy] = useState(!placesOverride);
  const [viewId, setViewId] = useState("world");
  const [search, setSearch] = useState("");
  const [searchPoints, setSearchPoints] = useState<ReferencePlaceMapPoint[] | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(focusPlaceId ?? null);
  const [studyPlaceIds, setStudyPlaceIds] = useState<Set<string>>(new Set());
  const [showNames, setShowNames] = useState(true);
  const [showUncertain, setShowUncertain] = useState(true);
  const [placeVisMode, setPlaceVisMode] = useState<PlaceVisMode>("major");
  const [geoLayers, setGeoLayers] = useState<{
    hydro: FeatureCollection<Geometry>;
    regions: FeatureCollection<Geometry>;
  } | null>(null);
  const [mapFailed, setMapFailed] = useState(false);

  const displayPoints = searchPoints ?? points;

  useEffect(() => {
    if (placesOverride) setPoints(placesOverride);
  }, [placesOverride]);

  useEffect(() => {
    let cancelled = false;
    void Promise.all([
      placesOverride
        ? Promise.resolve(placesOverride)
        : api.referencePlacesMapPoints(1500),
      fetch("/map/atlas/static/manifest.json").then(async (r) => {
        if (!r.ok) throw new Error(`manifest HTTP ${r.status}`);
        return (await r.json()) as StaticAtlasManifest;
      }),
      fetch("/map/atlas/hydro-labels.geojson").then((r) =>
        r.ok ? r.json() : { type: "FeatureCollection", features: [] },
      ),
      fetch("/map/atlas/biblical-regions.geojson").then((r) =>
        r.ok ? r.json() : { type: "FeatureCollection", features: [] },
      ),
    ])
      .then(([rows, man, hydro, regions]) => {
        if (cancelled) return;
        if (!placesOverride) setPoints(rows);
        if (!man.views?.length) throw new Error("static atlas manifest has no views");
        setManifest(man);
        setGeoLayers({ hydro, regions });
        setLoadError(null);
        setBusy(false);
      })
      .catch((e: unknown) => {
        if (cancelled) return;
        setLoadError(e instanceof Error ? e.message : String(e));
        setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [placesOverride]);

  useEffect(() => {
    if (focusPlaceId) setSelectedId(focusPlaceId);
  }, [focusPlaceId]);

  useEffect(() => {
    if (!focusPlaceId || points.length === 0 || !manifest) return;
    const p = points.find((x) => x.id === focusPlaceId);
    if (p) setViewId(pickViewForPlace(p, manifest.views).id);
  }, [focusPlaceId, points, manifest]);

  useEffect(() => {
    const q = search.trim();
    if (!q) {
      setSearchPoints(null);
      return;
    }
    const t = window.setTimeout(() => {
      void api.referencePlacesMapSearch(q, 40).then((hits) => {
        setSearchPoints(hits);
        if (hits.length === 1 && manifest) {
          const p = hits[0]!;
          setSelectedId(p.id);
          setViewId(pickViewForPlace(p, manifest.views).id);
        } else if (hits.length > 0 && manifest && selectedId) {
          const p = hits.find((h) => h.id === selectedId) ?? hits[0]!;
          setViewId(pickViewForPlace(p, manifest.views).id);
        }
      });
    }, 200);
    return () => window.clearTimeout(t);
  }, [search, manifest, selectedId]);

  useEffect(() => {
    const first = app?.selectedRefs[0];
    if (!first) {
      setStudyPlaceIds(new Set());
      return;
    }
    let cancelled = false;
    void api
      .referenceEntitiesAtVerse(first.osis_id, first.chapter, first.verse, "place")
      .then((rows) => {
        if (!cancelled) setStudyPlaceIds(new Set(rows.map((r) => r.entity_id)));
      });
    return () => {
      cancelled = true;
    };
  }, [app?.selectedRefs]);

  const fallback = (message: string) => (
    <AtlasPlaceListFallback
      places={points}
      search={search}
      onSearchChange={setSearch}
      selectedId={selectedId}
      onSelectPlace={setSelectedId}
      studyPlaceIds={studyPlaceIds}
      errorMessage={message}
      tabs={tabs}
      app={app}
    />
  );

  if (busy) return <p className="vf-muted">Loading atlas…</p>;
  if (loadError || !manifest) {
    return fallback(
      loadError ? `Atlas maps could not be loaded (${loadError}).` : "Atlas maps are unavailable.",
    );
  }
  if (mapFailed) return fallback("A map image could not be displayed.");

  return (
    <AtlasErrorBoundary
      tabs={tabs}
      app={app}
      places={points}
      search={search}
      onSearchChange={setSearch}
      selectedId={selectedId}
      onSelectPlace={setSelectedId}
      studyPlaceIds={studyPlaceIds}
    >
      <StaticAtlasMapView
        manifest={manifest}
        points={displayPoints}
        viewId={viewId}
        onViewIdChange={setViewId}
        search={search}
        onSearchChange={setSearch}
        selectedId={selectedId}
        onSelectId={setSelectedId}
        studyPlaceIds={studyPlaceIds}
        showNames={showNames}
        onToggleNames={() => setShowNames((v) => !v)}
        showUncertain={showUncertain}
        onToggleUncertain={() => setShowUncertain((v) => !v)}
        placeVisMode={placeVisMode}
        onPlaceVisModeChange={setPlaceVisMode}
        geoLayers={geoLayers}
        onImageError={() => setMapFailed(true)}
        tabs={tabs}
        app={app}
      />
    </AtlasErrorBoundary>
  );
}