import { geoEquirectangular, geoPath } from "d3-geo";
import type { FeatureCollection, Geometry } from "geojson";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "../../../api/client";
import { clusterMapPoints, clusterCellSize } from "../../../lib/atlas/cluster";
import {
  layoutScreenLabels,
  type ScreenLabel,
} from "../../../lib/atlas/atlasScreenLabels";
import {
  placeLabelEligible,
  sortPlacesForLabels,
  type LabelBox,
} from "../../../lib/atlas/labels";
import { ATLAS_PRESETS } from "../../../lib/atlas/presets";
import { scaleBarLabel } from "../../../lib/atlas/scaleBar";
import {
  layerToScreen,
  lonLatToLayer,
  presetBounds,
  viewTransformForBounds,
  type LonLatBounds,
} from "../../../lib/atlas/atlasViewTransform";
import { MAP_LABEL_PX, MAP_MARKER_RADIUS } from "../../../lib/mapProjection";
import type { ReferencePlaceMapPoint } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { MapPlacePanel } from "./MapPlacePanel";

const DEFAULT_MAP_W = 920;
const DEFAULT_MAP_H = 520;
const GEO_HYDRO_LABEL_PX = 12;
const GEO_REGION_LABEL_PX = 13;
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

export function BiblicalAtlas({
  focusPlaceId,
  tabs,
  app,
  placesOverride,
  snapshotMode,
}: {
  focusPlaceId?: string | null;
  tabs: ResearchTabsApi;
  app?: App;
  /** Test/snapshot harness: skip Tauri place fetch. */
  placesOverride?: ReferencePlaceMapPoint[] | null;
  snapshotMode?: boolean;
}) {
  const [points, setPoints] = useState<ReferencePlaceMapPoint[]>([]);
  const [worldLayers, setWorldLayers] = useState<BaseLayers | null>(null);
  const [regionLayers, setRegionLayers] = useState<BaseLayers | null>(null);
  const [overlays, setOverlays] = useState<OverlayLayers | null>(null);
  const [terrainMeta, setTerrainMeta] = useState<TerrainMeta | null>(null);
  const [terrainAvailable, setTerrainAvailable] = useState(false);
  const [mapW, setMapW] = useState(DEFAULT_MAP_W);
  const [mapH, setMapH] = useState(DEFAULT_MAP_H);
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
    terrain: false,
    hydro: true,
    places: true,
    placeNames: true,
    regions: true,
    uncertain: true,
  });
  const [fullscreen, setFullscreen] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const mapShellRef = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; y: number; tx: number; ty: number } | null>(null);

  useEffect(() => {
    const el = mapShellRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      const rect = entries[0]?.contentRect;
      if (!rect) return;
      setMapW(Math.max(480, Math.floor(rect.width)));
      setMapH(Math.max(320, Math.floor(rect.height)));
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useEffect(() => {
    if (placesOverride) {
      setPoints(placesOverride);
    }
  }, [placesOverride]);

  useEffect(() => {
    void Promise.all([
      fetch("/map/MANIFEST.json")
        .then((r) => (r.ok ? r.json() : null))
        .catch(() => null),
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
        manifest,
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
        const terrainOn = manifest?.terrain_built === true;
        setTerrainAvailable(terrainOn);
        if (!placesOverride) setPoints(rows);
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
        if (terrainOn && tMeta?.bounds) setTerrainMeta({ bounds: tMeta.bounds });
        setBusy(false);
      },
    );
  }, [placesOverride]);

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
    () => geoEquirectangular().fitSize([mapW, mapH], { type: "Sphere" }),
    [mapW, mapH],
  );
  const path = useMemo(() => geoPath(projection), [projection]);

  const useRegionDetail = scale >= 1.05;
  const activeBase = useRegionDetail && regionLayers ? regionLayers : worldLayers;

  const displayPoints = useMemo(() => {
    const src = searchHits ?? points;
    return src.filter((p) => layerVis.uncertain || p.confidence == null || p.confidence >= 0.5);
  }, [points, searchHits, layerVis.uncertain]);

  const applyViewTransform = useCallback(
    (bounds: LonLatBounds, pad: number, maxScaleCap: number = MAX_SCALE) => {
      const t = viewTransformForBounds(projection, bounds, mapW, mapH, pad);
      setScale(Math.min(maxScaleCap, Math.max(MIN_SCALE, t.scale)));
      setTx(t.tx);
      setTy(t.ty);
    },
    [projection, mapW, mapH],
  );

  const fitToPreset = useCallback(
    (presetId: string) => {
      const p = ATLAS_PRESETS.find((x) => x.id === presetId) ?? ATLAS_PRESETS[0]!;
      applyViewTransform(presetBounds(p), 18);
    },
    [applyViewTransform],
  );

  const fitToPlaces = useCallback(
    (list: ReferencePlaceMapPoint[]) => {
      if (list.length === 0) return;
      const lons = list.map((p) => p.longitude);
      const lats = list.map((p) => p.latitude);
      const padLon = list.length === 1 ? 0.45 : 0.2;
      const padLat = list.length === 1 ? 0.35 : 0.15;
      const bounds: LonLatBounds = {
        minLon: Math.min(...lons) - padLon,
        maxLon: Math.max(...lons) + padLon,
        minLat: Math.min(...lats) - padLat,
        maxLat: Math.max(...lats) + padLat,
      };
      const cap = list.length === 1 ? 6 : MAX_SCALE;
      applyViewTransform(bounds, 14, cap);
    },
    [applyViewTransform],
  );

  useEffect(() => {
    if (!busy && !focusPlaceId) fitToPreset("world");
  }, [busy, focusPlaceId, fitToPreset]);

  useEffect(() => {
    if (!focusPlaceId || busy) return;
    const p = points.find((x) => x.id === focusPlaceId);
    if (p) fitToPlaces([p]);
  }, [focusPlaceId, busy, points, fitToPlaces]);

  useEffect(() => {
    if (!snapshotMode) return;
    (window as unknown as { __ATLAS_SNAPSHOT__?: Record<string, unknown> }).__ATLAS_SNAPSHOT__ = {
      applyPreset: (id: string) => fitToPreset(id),
      selectPlaceByQuery: (q: string) => {
        const needle = q.trim().toLowerCase();
        const hit = points.find((p) => p.display_name.toLowerCase().includes(needle));
        if (hit) {
          setSelectedId(hit.id);
          fitToPlaces([hit]);
        }
      },
    };
  }, [snapshotMode, fitToPreset, fitToPlaces, points]);

  const screenItems = useMemo(() => {
    const pad = 40;
    return displayPoints
      .map((place) => {
        const { x, y } = lonLatToLayer(projection, place.longitude, place.latitude);
        const { sx, sy } = layerToScreen(x, y, tx, ty, scale);
        return { place, sx, sy };
      })
      .filter(
        ({ sx, sy }) =>
          sx >= -pad && sx <= mapW + pad && sy >= -pad && sy <= mapH + pad,
      );
  }, [displayPoints, projection, tx, ty, scale, mapW, mapH]);

  const clustered = useMemo(
    () => clusterMapPoints(screenItems, clusterCellSize(scale)),
    [screenItems, scale],
  );

  const screenLabels = useMemo((): ScreenLabel[] => {
    const placed: LabelBox[] = [];
    const positions = new Map<string, { sx: number; sy: number }>();
    const candidates: Omit<ScreenLabel, "sx" | "sy">[] = [];
    const inView = (sx: number, sy: number) =>
      sx >= -60 && sx <= mapW + 60 && sy >= -30 && sy <= mapH + 30;

    if (layerVis.hydro && overlays && scale >= 1.35) {
      overlays.hydroLabels.features.forEach((f, i) => {
        if (f.geometry?.type !== "Point") return;
        const [lon, lat] = f.geometry.coordinates as [number, number];
        const { x, y } = lonLatToLayer(projection, lon, lat);
        const { sx, sy } = layerToScreen(x, y, tx, ty, scale);
        if (!inView(sx, sy)) return;
        const name = (f.properties as { name?: string })?.name ?? "";
        if (!name) return;
        const id = `hydro:${i}`;
        positions.set(id, { sx, sy });
        candidates.push({
          id,
          text: name,
          priority: 28,
          fontSize: GEO_HYDRO_LABEL_PX,
          className: "atlas-map__hydro-label",
        });
      });
    }
    if (layerVis.regions && overlays && scale >= 2) {
      overlays.biblicalRegions.features.forEach((f, i) => {
        if (f.geometry?.type !== "Point") return;
        const [lon, lat] = f.geometry.coordinates as [number, number];
        const { x, y } = lonLatToLayer(projection, lon, lat);
        const { sx, sy } = layerToScreen(x, y, tx, ty, scale);
        if (!inView(sx, sy)) return;
        const name = (f.properties as { name?: string })?.name ?? "";
        if (!name) return;
        const id = `region:${i}`;
        positions.set(id, { sx, sy });
        candidates.push({
          id,
          text: name,
          priority: 22,
          fontSize: GEO_REGION_LABEL_PX,
          className: "atlas-map__region-label",
        });
      });
    }
    const geo = layoutScreenLabels(candidates, positions, placed, {
      offsetX: 0,
      offsetY: 2,
      maxLabels: 11,
    });

    const placeCandidates: Omit<ScreenLabel, "sx" | "sy">[] = [];
    if (layerVis.placeNames) {
      const searchActive = search.trim().length > 0;
      for (const place of sortPlacesForLabels(displayPoints)) {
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
        let priority = place.label_priority ?? 10;
        if (studyPlaceIds.has(place.id)) priority += 40;
        if (place.id === hoveredId) priority += 25;
        if (place.id === selectedId) priority += 80;
        positions.set(place.id, { sx: screen.sx, sy: screen.sy });
        placeCandidates.push({
          id: place.id,
          text: place.display_name,
          priority,
          fontSize: MAP_LABEL_PX,
          className:
            place.id === selectedId
              ? "atlas-map__marker-label--focus"
              : "atlas-map__marker-label",
        });
      }
    }
    const places = layoutScreenLabels(placeCandidates, positions, placed, {
      offsetX: MAP_MARKER_RADIUS.normal + 5,
      offsetY: -5,
      maxLabels: 26,
    });
    return [...geo, ...places];
  }, [
    overlays,
    layerVis.hydro,
    layerVis.regions,
    layerVis.placeNames,
    projection,
    scale,
    tx,
    ty,
    mapW,
    mapH,
    displayPoints,
    screenItems,
    selectedId,
    hoveredId,
    search,
    studyPlaceIds,
  ]);

  const centerLat = useMemo(() => {
    const cx = (mapW / 2 - tx) / scale;
    const cy = (mapH / 2 - ty) / scale;
    const inv = projection.invert?.([cx, cy]);
    return inv?.[1] ?? 32;
  }, [projection, tx, ty, scale, mapW, mapH]);

  const terrainRect = useMemo(() => {
    if (!terrainAvailable || !terrainMeta) return null;
    const [minLon, minLat, maxLon, maxLat] = terrainMeta.bounds;
    const tl = lonLatToLayer(projection, minLon, maxLat);
    const br = lonLatToLayer(projection, maxLon, minLat);
    return {
      x: Math.min(tl.x, br.x),
      y: Math.min(tl.y, br.y),
      w: Math.abs(br.x - tl.x),
      h: Math.abs(br.y - tl.y),
    };
  }, [terrainAvailable, terrainMeta, projection]);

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
            ...(terrainAvailable ? ([["terrain", "Terrain"]] as const) : []),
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
          <div ref={mapShellRef} className="biblical-atlas__map-shell">
          <svg
            className="biblical-atlas__svg"
            viewBox={`0 0 ${mapW} ${mapH}`}
            preserveAspectRatio="none"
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
              <rect
                className="atlas-map__ocean-bg"
                x={0}
                y={0}
                width={mapW}
                height={mapH}
              />
              {layerVis.terrain && terrainRect && (
                <image
                  href="/map/atlas/terrain-biblical.webp"
                  x={terrainRect.x}
                  y={terrainRect.y}
                  width={terrainRect.w}
                  height={terrainRect.h}
                  opacity={0.5}
                  preserveAspectRatio="none"
                />
              )}
              {activeBase && (
                <>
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
            <g className="atlas-map__scale">
              <rect
                x={12}
                y={mapH - 28}
                width={96}
                height={6}
                className="atlas-map__scale-bar"
              />
              <text x={12} y={mapH - 32} className="atlas-map__scale-text">
                {scaleBarLabel(scale, centerLat, mapW)}
              </text>
            </g>
          </svg>
          <div className="atlas-map__label-overlay" aria-hidden>
            {screenLabels.map((lbl) => (
              <span
                key={lbl.id}
                className={lbl.className}
                style={{
                  left: lbl.sx,
                  top: lbl.sy,
                  fontSize: `${lbl.fontSize}px`,
                }}
              >
                {lbl.text}
              </span>
            ))}
          </div>
          </div>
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