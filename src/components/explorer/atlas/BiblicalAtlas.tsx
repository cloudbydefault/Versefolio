import { useEffect, useMemo, useState } from "react";
import { api } from "../../../api/client";
import { placeLabelEligible } from "../../../lib/atlas/labels";
import { latLonToPercent, pointInBounds } from "../../../lib/atlas/static/projection";
import { pickViewById, pickViewForPlace } from "../../../lib/atlas/static/pickView";
import type { StaticAtlasManifest, StaticAtlasView } from "../../../lib/atlas/static/types";
import type { ReferencePlaceMapPoint } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { AtlasErrorBoundary } from "./AtlasErrorBoundary";
import { AtlasPlaceListFallback } from "./AtlasPlaceListFallback";
import { MapPlacePanel } from "./MapPlacePanel";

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
  onImageError: () => void;
  tabs: ResearchTabsApi;
  app?: App;
}) {
  const views = manifest.views;
  const view = useMemo(() => pickViewById(views, viewId), [views, viewId]);
  const searchActive = search.trim().length > 0;
  const scale = labelScaleForView(view.id);

  const visiblePlaces = useMemo(() => {
    return points.filter((p) => {
      if (!pointInBounds(p.latitude, p.longitude, view.bounds)) return false;
      if (!showUncertain && p.confidence != null && p.confidence < 0.5) return false;
      return true;
    });
  }, [points, view.bounds, showUncertain]);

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
      </div>
      <div className="biblical-atlas__view-tabs" role="tablist" aria-label="Regional maps">
        {views.map((v) => (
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
      <div className="biblical-atlas__body">
        <StaticAtlasFigure
          view={view}
          places={visiblePlaces}
          selectedId={selectedId}
          studyPlaceIds={studyPlaceIds}
          showNames={showNames}
          searchActive={searchActive}
          scale={scale}
          attribution={manifest.attribution}
          onSelect={(id) => onSelectId(id)}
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

function StaticAtlasFigure({
  view,
  places,
  selectedId,
  studyPlaceIds,
  showNames,
  searchActive,
  scale,
  attribution,
  onSelect,
  onImageError,
}: {
  view: StaticAtlasView;
  places: ReferencePlaceMapPoint[];
  selectedId: string | null;
  studyPlaceIds: Set<string>;
  showNames: boolean;
  searchActive: boolean;
  scale: number;
  attribution: string;
  onSelect: (id: string) => void;
  onImageError: () => void;
}) {
  return (
    <figure className="static-atlas__figure">
      <div className="static-atlas__stage">
        <img
          className="static-atlas__image"
          src={view.image}
          width={view.width}
          height={view.height}
          alt={`${view.label} map`}
          onError={onImageError}
        />
        <div className="static-atlas__markers" aria-label="Biblical place markers">
          {places.map((place) => {
            const { leftPct, topPct } = latLonToPercent(
              place.latitude,
              place.longitude,
              view.bounds,
            );
            const uncertain = place.confidence != null && place.confidence < 0.5;
            const isFocus = place.id === selectedId;
            const isSearchHit = searchActive;
            const isStudy = studyPlaceIds.has(place.id);
            const showName =
              showNames &&
              (isFocus ||
                isStudy ||
                placeLabelEligible(place, scale, {
                  selectedId,
                  hoveredId: null,
                  searchActive,
                  studyIds: studyPlaceIds,
                }));
            return (
              <button
                key={place.id}
                type="button"
                className={[
                  "static-atlas__marker",
                  isFocus ? "static-atlas__marker--focus" : "",
                  isSearchHit ? "static-atlas__marker--search" : "",
                  uncertain ? "static-atlas__marker--uncertain" : "",
                  isStudy ? "static-atlas__marker--study" : "",
                ]
                  .filter(Boolean)
                  .join(" ")}
                style={{ left: `${leftPct}%`, top: `${topPct}%` }}
                title={place.display_name}
                aria-label={place.display_name}
                onClick={() => onSelect(place.id)}
              >
                {showName && (
                  <span className="static-atlas__marker-label">{place.display_name}</span>
                )}
              </button>
            );
          })}
        </div>
      </div>
      <figcaption className="static-atlas__caption vf-small vf-muted">
        {view.label} · {attribution}
      </figcaption>
    </figure>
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
    ])
      .then(([rows, man]) => {
        if (cancelled) return;
        if (!placesOverride) setPoints(rows);
        if (!man.views?.length) throw new Error("static atlas manifest has no views");
        setManifest(man);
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
        onImageError={() => setMapFailed(true)}
        tabs={tabs}
        app={app}
      />
    </AtlasErrorBoundary>
  );
}