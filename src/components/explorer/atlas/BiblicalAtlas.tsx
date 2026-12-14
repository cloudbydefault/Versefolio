import { geoEquirectangular, geoPath } from "d3-geo";
import type { FeatureCollection, Geometry } from "geojson";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "../../../api/client";
import { clusterMapPoints, clusterCellSize } from "../../../lib/atlas/cluster";
import {
  collides,
  placeLabelEligible,
  sortPlacesForLabels,
  type LabelBox,
} from "../../../lib/atlas/labels";
import { ATLAS_PRESETS } from "../../../lib/atlas/presets";
import { scaleBarLabel } from "../../../lib/atlas/scaleBar";
import {
  MAP_LABEL_PX,
  MAP_MARKER_RADIUS,
  mapLayerToScreen,
} from "../../../lib/mapProjection";
import type { ReferencePlaceMapPoint } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { MapPlacePanel } from "./MapPlacePanel";

const WIDTH = 920;
const HEIGHT = 520;
const MIN_SCALE = 0.35;
const MAX_SCALE = 14;

type BaseLayers = {
  land: FeatureCollection<Geometry>;
  ocean: FeatureCollection<Geometry>;
  rivers: FeatureCollection<Geometry>;
  lakes: FeatureCollection<Geometry>;
  coastline?: FeatureCollection<Geometry>;
};

type OverlayLayers = {
  hydroLabels: FeatureCollection<Geometry>;
  biblicalRegions: FeatureCollection<Geometry>;
};

type TerrainMeta = { bounds: [number, number, number, number] };

type App = ReturnType<typeof useVersefolioApp>;

function projectPoint(lon: number, lat: number, width: number, height: number) {
  const proj = geoEquirectangular().fitSize([width, height], { type: "Sphere" });
  const [x, y] = proj([lon, lat]) ?? [0, 0];
  return { x, y };
}

function layerRectForBounds(
  bounds: [number, number, number, number],
  width: number,
  height: number,
) {
  const proj = geoEquirectangular().fitSize([width, height], { type: "Sphere" });
  const [minLon, minLat, maxLon, maxLat] = bounds;
  const [x0, y0] = proj([minLon, maxLat]) ?? [0, 0];
  const [x1, y1] = proj([maxLon, minLat]) ?? [0, 0];
  return { x: Math.min(x0, x1), y: Math.min(y0, y1), w: Math.abs(x1 - x0), h: Math.abs(y1 - y0) };
}

export function BiblicalAtlas({
  focusPlaceId,
  tabs,
  app,
}: {
  focusPlaceId?: string | null;
  tabs: ResearchTabsApi;
  app?: App;
}) {
  const [points, setPoints] = useState<ReferencePlaceMapPoint[]>([]);
  const [worldLayers, setWorldLayers] = useState<BaseLayers | null>(null);
  const [regionLayers, setRegionLayers] = useState<BaseLayers | null>(null);
  const [overlays, setOverlays] = useState<OverlayLayers | null>(null);
  const [terrainMeta, setTerrainMeta] = useState<TerrainMeta | null>(null);
  const [busy, setBusy] = useState(true);
  const [scale, setScale] = useState(1);
  const [tx, setTx] = useState(0);
  const [ty, setTy] = useState(0);
  const [search, setSearch] = useState("");
  const [searchHits, setSearchHits] = useState<ReferencePlaceMapPoint[] | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(focusPlaceId ?? null);
  const [hoveredId, setHoveredId] = useState<string | null>(null);
  const [studyPlaceIds, setStudyPlaceIds] = useState<Set<string>>(new Set());
  const [layerVis, setLayerVis] = useState({
    terrain: true,
    hydro: true,
    places: true,
    placeNames: true,
    regions: true,
    uncertain: true,
  });
  const [fullscreen, setFullscreen] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; y: number; tx: number; ty: number } | null>(null);

  useEffect(() => {
    void Promise.all([
      api.referencePlacesMapPoints(1500),
      fetch("/map/atlas/world/ne_110m_land.geojson").then((r) => r.json()),
      fetch("/map/atlas/world/ne_110m_ocean.geojson").then((r) => r.json()),
      fetch("/map/atlas/world/ne_110m_rivers_lake_centerlines.geojson").then((r) => r.json()),
      fetch("/map/atlas/world/ne_110m_lakes.geojson").then((r) => r.json()),
      fetch("/map/atlas/region/ne10m_land.geojson")
        .then((r) => (r.ok ? r.json() : null))
        .catch(() => null),
      fetch("/map/atlas/region/ne10m_ocean.geojson")
        .then((r) => (r.ok ? r.json() : null))
        .catch(() => null),
      fetch("/map/atlas/region/ne10m_rivers_lake_centerlines.geojson")
        .then((r) => (r.ok ? r.json() : null))
        .catch(() => null),
      fetch("/map/atlas/region/ne10m_lakes.geojson")
        .then((r) => (r.ok ? r.json() : null))
        .catch(() => null),
      fetch("/map/atlas/region/ne10m_coastline.geojson")
        .then((r) => (r.ok ? r.json() : null))
        .catch(() => null),
      fetch("/map/atlas/hydro-labels.geojson")
        .then((r) => (r.ok ? r.json() : { type: "FeatureCollection", features: [] }))
        .catch(() => ({ type: "FeatureCollection", features: [] })),
      fetch("/map/atlas/biblical-regions.geojson")
        .then((r) => (r.ok ? r.json() : { type: "FeatureCollection", features: [] }))
        .catch(() => ({ type: "FeatureCollection", features: [] })),
      fetch("/map/atlas/terrain-biblical.meta.json")
        .then((r) => (r.ok ? r.json() : null))
        .catch(() => null),
    ]).then(
      ([
        rows,
        land,
        ocean,
        rivers,
        lakes,
        rLand,
        rOcean,
        rRivers,
        rLakes,
        rCoast,
        hydro,
        regions,
        tMeta,
      ]) => {
        setPoints(rows);
        setWorldLayers({ land, ocean, rivers, lakes });
        if (rLand && rOcean) {
          setRegionLayers({
            land: rLand,
            ocean: rOcean,
            rivers: rRivers ?? { type: "FeatureCollection", features: [] },
            lakes: rLakes ?? { type: "FeatureCollection", features: [] },
            coastline: rCoast ?? undefined,
          });
        }
        setOverlays({
          hydroLabels: hydro,
          biblicalRegions: regions,
        });
        if (tMeta?.bounds) setTerrainMeta({ bounds: tMeta.bounds });
        setBusy(false);
      },
    );
  }, []);

  useEffect(() => {
    if (focusPlaceId) setSelectedId(focusPlaceId);
  }, [focusPlaceId]);

  useEffect(() => {
    const q = search.trim();
    if (!q) {
      setSearchHits(null);
      return;
    }
    const t = window.setTimeout(() => {
      void api.referencePlacesMapSearch(q, 40).then(setSearchHits);
    }, 200);
    return () => window.clearTimeout(t);
  }, [search]);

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

  const projection = useMemo(
    () => geoEquirectangular().fitSize([WIDTH, HEIGHT], { type: "Sphere" }),
    [],
  );
  const path = useMemo(() => geoPath(projection), [projection]);

  const useRegionDetail = scale >= 1.05;
  const activeBase = useRegionDetail && regionLayers ? regionLayers : worldLayers;

  const displayPoints = useMemo(() => {
    const src = searchHits ?? points;
    return src.filter((p) => layerVis.uncertain || p.confidence == null || p.confidence >= 0.5);
  }, [points, searchHits, layerVis.uncertain]);

  const fitToPreset = useCallback((presetId: string) => {
    const p = ATLAS_PRESETS.find((x) => x.id === presetId) ?? ATLAS_PRESETS[0]!;
    const pad = 16;
    const w = p.lon.max - p.lon.min;
    const h = p.lat.max - p.lat.min;
    const sx = (WIDTH - pad * 2) / (w / 360) / WIDTH;
    const sy = (HEIGHT - pad * 2) / (h / 180) / HEIGHT;
    const nextScale = Math.min(MAX_SCALE, Math.max(MIN_SCALE, Math.min(sx, sy) * 1.9));
    const cx = (p.lon.min + p.lon.max) / 2;
    const cy = (p.lat.min + p.lat.max) / 2;
    const center = projectPoint(cx, cy, WIDTH, HEIGHT);
    setScale(nextScale);
    setTx(WIDTH / 2 - center.x * nextScale);
    setTy(HEIGHT / 2 - center.y * nextScale);
  }, []);

  const fitToPlaces = useCallback((list: ReferencePlaceMapPoint[]) => {
    if (list.length === 0) return;
    const lons = list.map((p) => p.longitude);
    const lats = list.map((p) => p.latitude);
    const minLon = Math.min(...lons);
    const maxLon = Math.max(...lons);
    const minLat = Math.min(...lats);
    const maxLat = Math.max(...lats);
    const pad = 12;
    const w = Math.max(0.8, maxLon - minLon);
    const h = Math.max(0.8, maxLat - minLat);
    const sx = (WIDTH - pad * 2) / (w / 360) / WIDTH;
    const sy = (HEIGHT - pad * 2) / (h / 180) / HEIGHT;
    const cap = list.length === 1 ? 5.5 : MAX_SCALE;
    const nextScale = Math.min(cap, Math.max(MIN_SCALE, Math.min(sx, sy) * 2.2));
    const cx = (minLon + maxLon) / 2;
    const cy = (minLat + maxLat) / 2;
    const center = projectPoint(cx, cy, WIDTH, HEIGHT);
    setScale(nextScale);
    setTx(WIDTH / 2 - center.x * nextScale);
    setTy(HEIGHT / 2 - center.y * nextScale);
  }, []);

  useEffect(() => {
    if (!busy && !focusPlaceId) fitToPreset("world");
  }, [busy, focusPlaceId, fitToPreset]);

  useEffect(() => {
    if (!focusPlaceId || busy) return;
    const p = points.find((x) => x.id === focusPlaceId);
    if (p) fitToPlaces([p]);
  }, [focusPlaceId, busy, points, fitToPlaces]);

  const screenItems = useMemo(() => {
    return displayPoints.map((place) => {
      const { x, y } = projectPoint(place.longitude, place.latitude, WIDTH, HEIGHT);
      const { sx, sy } = mapLayerToScreen(x, y, tx, ty, scale);
      return { place, sx, sy };
    });
  }, [displayPoints, tx, ty, scale]);

  const clustered = useMemo(
    () => clusterMapPoints(screenItems, clusterCellSize(scale)),
    [screenItems, scale],
  );

  const labelBoxes: LabelBox[] = [];
  const placeLabels = useMemo(() => {
    if (!layerVis.placeNames) return [];
    const candidates = sortPlacesForLabels(displayPoints);
    const out: { place: ReferencePlaceMapPoint; sx: number; sy: number; text: string }[] = [];
    const searchActive = search.trim().length > 0;
    for (const place of candidates) {
      const screen = screenItems.find((s) => s.place.id === place.id);
      if (!screen) continue;
      if (
        !placeLabelEligible(place, scale, {
          selectedId,
          hoveredId,
          searchActive,
          studyIds: studyPlaceIds,
        })
      ) {
        continue;
      }
      const text = place.display_name;
      const w = text.length * (MAP_LABEL_PX * 0.55);
      const box: LabelBox = { x: screen.sx + 8, y: screen.sy - MAP_LABEL_PX - 2, w, h: MAP_LABEL_PX + 4 };
      if (collides(box, labelBoxes)) continue;
      labelBoxes.push(box);
      out.push({ place, sx: screen.sx, sy: screen.sy, text });
      if (out.length >= 28) break;
    }
    return out;
    // eslint-disable-next-line react-hooks/exhaustive-deps -- labelBoxes mutated per render pass
  }, [displayPoints, screenItems, scale, selectedId, hoveredId, search, studyPlaceIds, layerVis.placeNames]);

  const centerLat = useMemo(() => {
    const cx = (WIDTH / 2 - tx) / scale;
    const cy = (HEIGHT / 2 - ty) / scale;
    const inv = projection.invert?.([cx, cy]);
    return inv?.[1] ?? 32;
  }, [projection, tx, ty, scale]);

  const terrainRect = terrainMeta
    ? layerRectForBounds(terrainMeta.bounds, WIDTH, HEIGHT)
    : null;

  const transform = `translate(${tx},${ty}) scale(${scale})`;

  const toggleFullscreen = () => {
    const el = containerRef.current;
    if (!el) return;
    if (!document.fullscreenElement) {
      void el.requestFullscreen();
      setFullscreen(true);
    } else {
      void document.exitFullscreen();
      setFullscreen(false);
    }
  };

  return (
    <div ref={containerRef} className={`biblical-atlas ${fullscreen ? "biblical-atlas--fullscreen" : ""}`}>
      <p className="vf-muted vf-small biblical-atlas__hint">
        Offline Biblical Atlas — modern physical geography (Natural Earth). Labels and markers are
        biblical places from the reference corpus; not ancient borders or routes.
      </p>
      <div className="biblical-atlas__toolbar">
        <input
          type="search"
          className="biblical-atlas__search vf-input"
          placeholder="Search biblical places…"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          aria-label="Search map places"
        />
        <div className="biblical-atlas__toolbar-group">
          <button type="button" className="vf-btn vf-btn--ghost" onClick={() => setScale((s) => Math.min(MAX_SCALE, s * 1.15))}>
            Zoom in
          </button>
          <button type="button" className="vf-btn vf-btn--ghost" onClick={() => setScale((s) => Math.max(MIN_SCALE, s / 1.15))}>
            Zoom out
          </button>
          <button type="button" className="vf-btn vf-btn--ghost" onClick={() => fitToPreset("world")}>
            Reset
          </button>
          <button
            type="button"
            className="vf-btn vf-btn--ghost"
            onClick={() => fitToPlaces(displayPoints.slice(0, 120))}
          >
            Fit results
          </button>
          <button type="button" className="vf-btn vf-btn--ghost" onClick={toggleFullscreen}>
            Fullscreen
          </button>
        </div>
        <select
          className="vf-select biblical-atlas__preset"
          aria-label="Regional preset"
          defaultValue=""
          onChange={(e) => {
            if (e.target.value) fitToPreset(e.target.value);
          }}
        >
          <option value="" disabled>
            Regional view…
          </option>
          {ATLAS_PRESETS.map((p) => (
            <option key={p.id} value={p.id}>
              {p.label}
            </option>
          ))}
        </select>
      </div>
      <div className="biblical-atlas__layers" role="group" aria-label="Map layers">
        {(
          [
            ["terrain", "Terrain"],
            ["hydro", "Rivers & seas"],
            ["places", "Places"],
            ["placeNames", "Place names"],
            ["regions", "Regions"],
            ["uncertain", "Uncertain"],
          ] as const
        ).map(([key, label]) => (
          <label key={key} className="biblical-atlas__layer">
            <input
              type="checkbox"
              checked={layerVis[key]}
              onChange={() => setLayerVis((v) => ({ ...v, [key]: !v[key] }))}
            />
            {label}
          </label>
        ))}
      </div>
      <div className="biblical-atlas__body">
        {busy ? (
          <p className="vf-muted">Loading atlas…</p>
        ) : (
          <svg
            className="biblical-atlas__svg"
            viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
            role="img"
            aria-label="Biblical atlas map"
            onWheel={(e) => {
              e.preventDefault();
              const factor = e.deltaY > 0 ? 0.92 : 1.08;
              setScale((s) => Math.min(MAX_SCALE, Math.max(MIN_SCALE, s * factor)));
            }}
            onPointerDown={(e) => {
              drag.current = { x: e.clientX, y: e.clientY, tx, ty };
              (e.target as Element).setPointerCapture(e.pointerId);
            }}
            onPointerMove={(e) => {
              if (!drag.current) return;
              setTx(drag.current.tx + (e.clientX - drag.current.x));
              setTy(drag.current.ty + (e.clientY - drag.current.y));
            }}
            onPointerUp={() => {
              drag.current = null;
            }}
            onPointerLeave={() => {
              drag.current = null;
            }}
          >
            <g transform={transform}>
              {layerVis.terrain && terrainRect && (
                <image
                  href="/map/atlas/terrain-biblical.webp"
                  x={terrainRect.x}
                  y={terrainRect.y}
                  width={terrainRect.w}
                  height={terrainRect.h}
                  opacity={0.55}
                  preserveAspectRatio="none"
                />
              )}
              {activeBase && (
                <>
                  <path className="atlas-map__ocean" d={path(activeBase.ocean) ?? ""} />
                  <path className="atlas-map__land" d={path(activeBase.land) ?? ""} />
                  {layerVis.hydro && (
                    <>
                      <path className="atlas-map__lakes" d={path(activeBase.lakes) ?? ""} />
                      <path className="atlas-map__rivers" d={path(activeBase.rivers) ?? ""} />
                    </>
                  )}
                  {activeBase.coastline && (
                    <path className="atlas-map__coast" d={path(activeBase.coastline) ?? ""} />
                  )}
                </>
              )}
              {layerVis.regions &&
                overlays?.biblicalRegions.features.map((f, i) => {
                  const coords = f.geometry?.type === "Point" ? f.geometry.coordinates : null;
                  if (!coords) return null;
                  const { x, y } = projectPoint(coords[0], coords[1], WIDTH, HEIGHT);
                  const name = (f.properties as { name?: string })?.name ?? "";
                  if (scale < 1.4) return null;
                  return (
                    <text key={i} x={x} y={y} className="atlas-map__region-label">
                      {name}
                    </text>
                  );
                })}
              {layerVis.hydro &&
                overlays?.hydroLabels.features.map((f, i) => {
                  const coords = f.geometry?.type === "Point" ? f.geometry.coordinates : null;
                  if (!coords) return null;
                  const { x, y } = projectPoint(coords[0], coords[1], WIDTH, HEIGHT);
                  const name = (f.properties as { name?: string })?.name ?? "";
                  return (
                    <text key={i} x={x} y={y} className="atlas-map__hydro-label">
                      {name}
                    </text>
                  );
                })}
            </g>
            {layerVis.places && (
              <g className="atlas-map__markers">
                {clustered.map((item) => {
                  if (item.kind === "cluster") {
                    return (
                      <g key={item.id}>
                        <circle
                          cx={item.sx}
                          cy={item.sy}
                          r={14}
                          className="atlas-map__cluster"
                          role="button"
                          tabIndex={0}
                          onClick={() => fitToPlaces(item.places)}
                        />
                        <text x={item.sx} y={item.sy + 4} textAnchor="middle" className="atlas-map__cluster-count">
                          {item.count}
                        </text>
                      </g>
                    );
                  }
                  const p = item.place;
                  const isFocus = p.id === selectedId;
                  const isStudy = studyPlaceIds.has(p.id);
                  const uncertain = p.confidence != null && p.confidence < 0.5;
                  const r = isFocus ? MAP_MARKER_RADIUS.focus : MAP_MARKER_RADIUS.normal;
                  return (
                    <g key={p.id}>
                      <circle
                        cx={item.sx}
                        cy={item.sy}
                        r={r}
                        className={[
                          "atlas-map__point",
                          uncertain ? "atlas-map__point--uncertain" : "",
                          isFocus ? "atlas-map__point--focus" : "",
                          isStudy ? "atlas-map__point--study" : "",
                        ]
                          .filter(Boolean)
                          .join(" ")}
                        strokeWidth={isFocus ? MAP_MARKER_RADIUS.stroke : undefined}
                        vectorEffect="non-scaling-stroke"
                        tabIndex={0}
                        role="button"
                        aria-label={p.display_name}
                        onPointerEnter={() => setHoveredId(p.id)}
                        onPointerLeave={() => setHoveredId((id) => (id === p.id ? null : id))}
                        onClick={() => setSelectedId(p.id)}
                      />
                    </g>
                  );
                })}
              </g>
            )}
            {layerVis.placeNames &&
              placeLabels.map(({ place, sx, sy, text }) => (
                <text
                  key={place.id}
                  x={sx + MAP_MARKER_RADIUS.focus + 4}
                  y={sy - 4}
                  className={
                    place.id === selectedId ? "atlas-map__marker-label--focus" : "atlas-map__marker-label"
                  }
                  style={{ fontSize: MAP_LABEL_PX }}
                >
                  {text}
                </text>
              ))}
            <g className="atlas-map__scale">
              <rect x={12} y={HEIGHT - 28} width={96} height={6} className="atlas-map__scale-bar" />
              <text x={12} y={HEIGHT - 32} className="atlas-map__scale-text">
                {scaleBarLabel(scale, centerLat, WIDTH)}
              </text>
            </g>
          </svg>
        )}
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
            onClose={() => setSelectedId(null)}
            onFit={() => {
              const p = points.find((x) => x.id === selectedId);
              if (p) fitToPlaces([p]);
            }}
          />
        )}
      </div>
    </div>
  );
}