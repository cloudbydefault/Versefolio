import type { FeatureCollection, Geometry } from "geojson";
import { useCallback, useEffect, useMemo, useState } from "react";
import { api } from "../../../api/client";
import { pickViewForSelection } from "../../../lib/atlas/static/atlasSelectionNav";
import type { PlaceTypeFilterId } from "../../../lib/atlas/static/atlasPlaceTypeFilter";
import { filterPlacesForOverlay } from "../../../lib/atlas/static/placeVisibility";
import { pointInBounds } from "../../../lib/atlas/static/projection";
import { pickViewById } from "../../../lib/atlas/static/pickView";
import type { PlaceOverlayMode, StaticAtlasManifest } from "../../../lib/atlas/static/types";
import type { ReferencePlaceMapPoint } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { Button } from "../../ui";
import { AtlasErrorBoundary } from "./AtlasErrorBoundary";
import { AtlasPlaceListFallback } from "./AtlasPlaceListFallback";
import { AtlasPlacePicker } from "./AtlasPlacePicker";
import { MapPlacePanel } from "./MapPlacePanel";
import { StaticAtlasViewport } from "./StaticAtlasViewport";

type App = ReturnType<typeof useVersefolioApp>;

function labelScaleForView(viewId: string): number {
  return viewId === "world" ? 1.0 : 2.4;
}

function StaticAtlasMapView({
  manifest,
  allPoints,
  listPlaces,
  viewId,
  onViewIdChange,
  checkedIds,
  onToggleChecked,
  activeId,
  onSetActive,
  studyPlaceIds,
  overlayMode,
  onOverlayModeChange,
  showUncertain,
  onToggleUncertain,
  geoLayers,
  outsideSelected,
  selectionRevision,
  fitRevision,
  onFitSelection,
  onImageError,
  tabs,
  app,
  listQuery,
  onListQueryChange,
  typeFilter,
  onTypeFilterChange,
  onSelectFromPassage,
  onClearSelection,
}: {
  manifest: StaticAtlasManifest;
  allPoints: ReferencePlaceMapPoint[];
  listPlaces: ReferencePlaceMapPoint[];
  viewId: string;
  onViewIdChange: (id: string) => void;
  checkedIds: Set<string>;
  onToggleChecked: (id: string, checked: boolean) => void;
  activeId: string | null;
  onSetActive: (id: string | null) => void;
  studyPlaceIds: Set<string>;
  overlayMode: PlaceOverlayMode;
  onOverlayModeChange: (m: PlaceOverlayMode) => void;
  showUncertain: boolean;
  onToggleUncertain: () => void;
  geoLayers: { hydro: FeatureCollection<Geometry>; regions: FeatureCollection<Geometry> } | null;
  outsideSelected: ReferencePlaceMapPoint[];
  selectionRevision: number;
  fitRevision: number;
  onFitSelection: () => void;
  onImageError: () => void;
  tabs: ResearchTabsApi;
  app?: App;
  listQuery: string;
  onListQueryChange: (q: string) => void;
  typeFilter: PlaceTypeFilterId;
  onTypeFilterChange: (id: PlaceTypeFilterId) => void;
  onSelectFromPassage: () => void;
  onClearSelection: () => void;
}) {
  const views = manifest.views;
  const overviewViews = useMemo(() => views.filter((v) => v.tier !== "study"), [views]);
  const studyViews = useMemo(() => views.filter((v) => v.tier === "study"), [views]);
  const view = useMemo(() => pickViewById(views, viewId), [views, viewId]);
  const scale = labelScaleForView(view.id);

  const selectedPlaces = useMemo(
    () => allPoints.filter((p) => checkedIds.has(p.id)),
    [allPoints, checkedIds],
  );

  const overlayInView = useMemo(() => {
    const inBounds = allPoints.filter((p) => {
      if (!pointInBounds(p.latitude, p.longitude, view.bounds)) return false;
      if (!showUncertain && p.confidence != null && p.confidence < 0.5) return false;
      return true;
    });
    return filterPlacesForOverlay(inBounds, overlayMode, { selectedIds: checkedIds, labelScale: scale });
  }, [allPoints, view.bounds, showUncertain, overlayMode, checkedIds, scale]);

  const mapPlaces = useMemo(() => {
    const byId = new Map<string, ReferencePlaceMapPoint>();
    for (const p of selectedPlaces) byId.set(p.id, p);
    for (const p of overlayInView) byId.set(p.id, p);
    return [...byId.values()];
  }, [selectedPlaces, overlayInView]);

  return (
    <div className="biblical-atlas biblical-atlas--workspace">
      <p className="vf-muted vf-small biblical-atlas__hint">
        Select places in the list to compare locations on offline Natural Earth regional maps.
      </p>
      <div className="biblical-atlas__workspace">
        <AtlasPlacePicker
          places={listPlaces}
          listQuery={listQuery}
          onListQueryChange={onListQueryChange}
          typeFilter={typeFilter}
          onTypeFilterChange={onTypeFilterChange}
          checkedIds={checkedIds}
          onToggleChecked={onToggleChecked}
          onClearSelection={onClearSelection}
          activeId={activeId}
          onSetActive={onSetActive}
          studyPlaceIds={studyPlaceIds}
          showUncertain={showUncertain}
        />
        <div className="biblical-atlas__map-column">
          <div className="biblical-atlas__map-toolbar">
            <Button variant="ghost" size="sm" type="button" onClick={onSelectFromPassage}>
              Select places from current passage
            </Button>
            <label className="biblical-atlas__layer">
              <input type="checkbox" checked={showUncertain} onChange={onToggleUncertain} />
              Uncertain locations
            </label>
            <label className="vf-small vf-muted">
              Reference overlay
              <select
                className="vf-select"
                value={overlayMode}
                onChange={(e) => onOverlayModeChange(e.target.value as PlaceOverlayMode)}
              >
                <option value="none">Off</option>
                <option value="major">Major places</option>
                <option value="all">All places</option>
              </select>
            </label>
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
          {outsideSelected.length > 0 && (
            <p className="vf-small biblical-atlas__outside" role="status">
              Not on this map:{" "}
              {outsideSelected.map((p) => p.display_name).join(", ")} — switch to Biblical World or a
              wider regional map.
            </p>
          )}
          {checkedIds.size === 0 && (
            <p className="vf-muted vf-small">Select one or more places in the list to show markers.</p>
          )}
          <StaticAtlasViewport
            view={view}
            views={views}
            places={mapPlaces}
            selectedIds={checkedIds}
            activeId={activeId}
            showNames
            attribution={manifest.attribution}
            hydroLabels={geoLayers?.hydro ?? null}
            regionLabels={geoLayers?.regions ?? null}
            onActivate={onSetActive}
            onOpenDetailedMap={onViewIdChange}
            onImageError={onImageError}
            selectedPlaces={selectedPlaces}
            selectionRevision={selectionRevision}
            fitRevision={fitRevision}
            onFitSelection={onFitSelection}
          />
          {activeId && app && (
            <MapPlacePanel
              placeId={activeId}
              app={app}
              tabs={tabs}
              onClose={() => onSetActive(null)}
              onFit={onFitSelection}
            />
          )}
        </div>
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
  const [listQuery, setListQuery] = useState("");
  const [aliasHits, setAliasHits] = useState<ReferencePlaceMapPoint[] | null>(null);
  const [checkedIds, setCheckedIds] = useState<Set<string>>(() => new Set());
  const [activeId, setActiveId] = useState<string | null>(focusPlaceId ?? null);
  const [studyPlaceIds, setStudyPlaceIds] = useState<Set<string>>(new Set());
  const [showUncertain, setShowUncertain] = useState(true);
  const [overlayMode, setOverlayMode] = useState<PlaceOverlayMode>("none");
  const [typeFilter, setTypeFilter] = useState<PlaceTypeFilterId>("all");
  const [outsideSelected, setOutsideSelected] = useState<ReferencePlaceMapPoint[]>([]);
  const [selectionRevision, setSelectionRevision] = useState(0);
  const [fitRevision, setFitRevision] = useState(0);
  const [geoLayers, setGeoLayers] = useState<{
    hydro: FeatureCollection<Geometry>;
    regions: FeatureCollection<Geometry>;
  } | null>(null);
  const [mapFailed, setMapFailed] = useState(false);
  const listPlaces = useMemo(() => {
    const byId = new Map<string, ReferencePlaceMapPoint>();
    for (const p of points) byId.set(p.id, p);
    if (aliasHits) for (const p of aliasHits) byId.set(p.id, p);
    for (const id of checkedIds) {
      const p = points.find((x) => x.id === id);
      if (p) byId.set(p.id, p);
    }
    return [...byId.values()].sort((a, b) => a.display_name.localeCompare(b.display_name));
  }, [points, aliasHits, checkedIds]);

  useEffect(() => {
    if (placesOverride) setPoints(placesOverride);
  }, [placesOverride]);

  useEffect(() => {
    let cancelled = false;
    void Promise.all([
      placesOverride ? Promise.resolve(placesOverride) : api.referencePlacesMapPoints(4000),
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
    const q = listQuery.trim();
    if (q.length < 2) {
      setAliasHits(null);
      return;
    }
    const t = window.setTimeout(() => {
      void api.referencePlacesMapSearch(q, 120).then(setAliasHits);
    }, 200);
    return () => window.clearTimeout(t);
  }, [listQuery]);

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

  const navigateSelection = useCallback(
    (ids: Set<string>) => {
      if (!manifest || ids.size === 0) {
        setOutsideSelected([]);
        return;
      }
      const selected = points.filter((p) => ids.has(p.id));
      const { view, outside } = pickViewForSelection(selected, manifest.views);
      setOutsideSelected(outside);
      setViewId(view.id);
      setSelectionRevision((r) => r + 1);
      setFitRevision((r) => r + 1);
    },
    [manifest, points],
  );

  const toggleChecked = useCallback(
    (id: string, checked: boolean) => {
      const next = new Set(checkedIds);
      if (checked) next.add(id);
      else next.delete(id);
      setCheckedIds(next);
      if (next.size === 0) setOutsideSelected([]);
      else navigateSelection(next);
      if (checked) setActiveId(id);
    },
    [checkedIds, navigateSelection],
  );

  const clearSelection = useCallback(() => {
    setCheckedIds(new Set());
    setOutsideSelected([]);
    setActiveId(null);
  }, []);

  const selectFromPassage = useCallback(() => {
    if (studyPlaceIds.size === 0) return;
    const ids = new Set(studyPlaceIds);
    setCheckedIds(ids);
    const first = [...ids][0];
    if (first) setActiveId(first);
    navigateSelection(ids);
  }, [studyPlaceIds, navigateSelection]);

  useEffect(() => {
    if (!focusPlaceId || !manifest) return;
    const ids = new Set([focusPlaceId]);
    setCheckedIds(ids);
    setActiveId(focusPlaceId);
    navigateSelection(ids);
  }, [focusPlaceId, manifest, navigateSelection]);

  const fallback = (message: string) => (
    <AtlasPlaceListFallback
      places={points}
      search={listQuery}
      onSearchChange={setListQuery}
      selectedId={activeId}
      onSelectPlace={setActiveId}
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
      search={listQuery}
      onSearchChange={setListQuery}
      selectedId={activeId}
      onSelectPlace={setActiveId}
      studyPlaceIds={studyPlaceIds}
    >
      <StaticAtlasMapView
        manifest={manifest}
        allPoints={points}
        listPlaces={listPlaces}
        viewId={viewId}
        onViewIdChange={setViewId}
        checkedIds={checkedIds}
        onToggleChecked={toggleChecked}
        onClearSelection={clearSelection}
        activeId={activeId}
        onSetActive={setActiveId}
        studyPlaceIds={studyPlaceIds}
        overlayMode={overlayMode}
        onOverlayModeChange={setOverlayMode}
        showUncertain={showUncertain}
        onToggleUncertain={() => setShowUncertain((v) => !v)}
        geoLayers={geoLayers}
        outsideSelected={outsideSelected}
        selectionRevision={selectionRevision}
        fitRevision={fitRevision}
        onFitSelection={() => setFitRevision((r) => r + 1)}
        onImageError={() => setMapFailed(true)}
        tabs={tabs}
        app={app}
        listQuery={listQuery}
        onListQueryChange={setListQuery}
        typeFilter={typeFilter}
        onTypeFilterChange={setTypeFilter}
        onSelectFromPassage={selectFromPassage}
      />
    </AtlasErrorBoundary>
  );
}