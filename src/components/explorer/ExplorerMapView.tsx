import { geoEquirectangular, geoPath } from "d3-geo";
import type { FeatureCollection, Geometry } from "geojson";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "../../api/client";
import {
  MAP_LABEL_PX,
  MAP_MARKER_RADIUS,
  mapLayerToScreen,
} from "../../lib/mapProjection";
import type { ReferencePlaceMapPoint } from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";

const WIDTH = 920;
const HEIGHT = 460;
const MIN_SCALE = 0.35;
const MAX_SCALE = 12;
/** Eastern Mediterranean, Egypt, and Mesopotamia — useful biblical geography default. */
const BIBLICAL_VIEW_LON = { min: 24, max: 55 };
const BIBLICAL_VIEW_LAT = { min: 24, max: 42 };

type MapLayers = {
  land: FeatureCollection<Geometry>;
  ocean: FeatureCollection<Geometry>;
  rivers: FeatureCollection<Geometry>;
  lakes: FeatureCollection<Geometry>;
};

function projectPoint(lon: number, lat: number, width: number, height: number) {
  const proj = geoEquirectangular().fitSize([width, height], {
    type: "Sphere",
  });
  const [x, y] = proj([lon, lat]) ?? [0, 0];
  return { x, y };
}

export function ExplorerMapView({
  focusPlaceId,
  tabs,
}: {
  focusPlaceId?: string | null;
  tabs: ResearchTabsApi;
}) {
  const [points, setPoints] = useState<ReferencePlaceMapPoint[]>([]);
  const [layers, setLayers] = useState<MapLayers | null>(null);
  const [busy, setBusy] = useState(true);
  const [scale, setScale] = useState(1);
  const [tx, setTx] = useState(0);
  const [ty, setTy] = useState(0);
  const [search, setSearch] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(focusPlaceId ?? null);
  const [hoveredId, setHoveredId] = useState<string | null>(null);
  const drag = useRef<{ x: number; y: number; tx: number; ty: number } | null>(null);
  const svgRef = useRef<SVGSVGElement>(null);

  useEffect(() => {
    void Promise.all([
      api.referencePlacesMapPoints(900),
      fetch("/map/ne_110m_land.geojson").then((r) => r.json()),
      fetch("/map/ne_110m_ocean.geojson").then((r) => r.json()),
      fetch("/map/ne_110m_rivers_lake_centerlines.geojson").then((r) => r.json()),
      fetch("/map/ne_110m_lakes.geojson").then((r) => r.json()),
    ]).then(([rows, land, ocean, rivers, lakes]) => {
      setPoints(rows);
      setLayers({
        land: land as FeatureCollection<Geometry>,
        ocean: ocean as FeatureCollection<Geometry>,
        rivers: rivers as FeatureCollection<Geometry>,
        lakes: lakes as FeatureCollection<Geometry>,
      });
      setBusy(false);
    });
  }, []);

  useEffect(() => {
    if (focusPlaceId) setSelectedId(focusPlaceId);
  }, [focusPlaceId]);

  const projection = useMemo(
    () => geoEquirectangular().fitSize([WIDTH, HEIGHT], { type: "Sphere" }),
    [],
  );
  const path = useMemo(() => geoPath(projection), [projection]);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return points;
    return points.filter((p) => p.display_name.toLowerCase().includes(q));
  }, [points, search]);

  const fitBiblicalViewport = useCallback(() => {
    const cx = (BIBLICAL_VIEW_LON.min + BIBLICAL_VIEW_LON.max) / 2;
    const cy = (BIBLICAL_VIEW_LAT.min + BIBLICAL_VIEW_LAT.max) / 2;
    const w = BIBLICAL_VIEW_LON.max - BIBLICAL_VIEW_LON.min;
    const h = BIBLICAL_VIEW_LAT.max - BIBLICAL_VIEW_LAT.min;
    const pad = 16;
    const sx = (WIDTH - pad * 2) / (w / 360) / WIDTH;
    const sy = (HEIGHT - pad * 2) / (h / 180) / HEIGHT;
    const nextScale = Math.min(MAX_SCALE, Math.max(MIN_SCALE, Math.min(sx, sy) * 1.85));
    const center = projectPoint(cx, cy, WIDTH, HEIGHT);
    setScale(nextScale);
    setTx(WIDTH / 2 - center.x * nextScale);
    setTy(HEIGHT / 2 - center.y * nextScale);
  }, []);

  useEffect(() => {
    if (!busy && points.length > 0 && !focusPlaceId) {
      fitBiblicalViewport();
    }
  }, [busy, points.length, focusPlaceId, fitBiblicalViewport]);

  const fitToPlaces = useCallback(
    (ids: ReferencePlaceMapPoint[]) => {
      if (ids.length === 0) return;
      const lons = ids.map((p) => p.longitude);
      const lats = ids.map((p) => p.latitude);
      const minLon = Math.min(...lons);
      const maxLon = Math.max(...lons);
      const minLat = Math.min(...lats);
      const maxLat = Math.max(...lats);
      const pad = 12;
      const w = Math.max(40, maxLon - minLon);
      const h = Math.max(40, maxLat - minLat);
      const sx = (WIDTH - pad * 2) / (w / 360) / WIDTH;
      const sy = (HEIGHT - pad * 2) / (h / 180) / HEIGHT;
      const cap = ids.length === 1 ? 4.5 : MAX_SCALE;
      const nextScale = Math.min(cap, Math.max(MIN_SCALE, Math.min(sx, sy) * 2.2));
      const cx = (minLon + maxLon) / 2;
      const cy = (minLat + maxLat) / 2;
      const center = projectPoint(cx, cy, WIDTH, HEIGHT);
      setScale(nextScale);
      setTx(WIDTH / 2 - center.x * nextScale);
      setTy(HEIGHT / 2 - center.y * nextScale);
    },
    [],
  );

  useEffect(() => {
    if (!focusPlaceId || busy) return;
    const p = points.find((x) => x.id === focusPlaceId);
    if (p) fitToPlaces([p]);
  }, [focusPlaceId, busy, points, fitToPlaces]);

  const resetView = () => {
    fitBiblicalViewport();
  };

  const onWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    const factor = e.deltaY > 0 ? 0.92 : 1.08;
    setScale((s) => Math.min(MAX_SCALE, Math.max(MIN_SCALE, s * factor)));
  };

  const onPointerDown = (e: React.PointerEvent) => {
    drag.current = { x: e.clientX, y: e.clientY, tx, ty };
    (e.target as Element).setPointerCapture(e.pointerId);
  };

  const onPointerMove = (e: React.PointerEvent) => {
    if (!drag.current) return;
    const dx = e.clientX - drag.current.x;
    const dy = e.clientY - drag.current.y;
    setTx(drag.current.tx + dx);
    setTy(drag.current.ty + dy);
  };

  const onPointerUp = () => {
    drag.current = null;
  };

  const transform = `translate(${tx},${ty}) scale(${scale})`;

  return (
    <div className="explorer-map">
      <p className="vf-muted vf-small explorer-map__hint">
        Offline physical basemap (Natural Earth 1:110m, modern geography). Biblical place markers
        may use uncertain identifications; not ancient borders or routes.
      </p>
      <div className="explorer-map__toolbar">
        <input
          type="search"
          className="explorer-map__search vf-input"
          placeholder="Search places…"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          aria-label="Search map places"
        />
        <button type="button" className="vf-btn vf-btn--ghost" onClick={resetView}>
          Reset view
        </button>
        <button
          type="button"
          className="vf-btn vf-btn--ghost"
          onClick={() => fitToPlaces(filtered.length ? filtered : points)}
        >
          Fit results
        </button>
      </div>
      {busy ? (
        <p className="vf-muted">Loading map…</p>
      ) : (
        <svg
          ref={svgRef}
          className="explorer-map__svg"
          viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
          role="img"
          aria-label="Biblical places on offline world map"
          onWheel={onWheel}
          onPointerDown={onPointerDown}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          onPointerLeave={onPointerUp}
        >
          <g transform={transform}>
            {layers && (
              <>
                <path className="explorer-map__ocean" d={path(layers.ocean) ?? ""} />
                <path className="explorer-map__land" d={path(layers.land) ?? ""} />
                <path className="explorer-map__rivers" d={path(layers.rivers) ?? ""} />
                <path className="explorer-map__lakes" d={path(layers.lakes) ?? ""} />
              </>
            )}
          </g>
          <g className="explorer-map__markers" pointerEvents="all">
            {[...filtered]
              .sort((a, b) => {
                const af = a.id === selectedId ? 1 : 0;
                const bf = b.id === selectedId ? 1 : 0;
                return af - bf;
              })
              .map((p) => {
                const { x, y } = projectPoint(p.longitude, p.latitude, WIDTH, HEIGHT);
                const { sx, sy } = mapLayerToScreen(x, y, tx, ty, scale);
                const isFocus = p.id === selectedId;
                const showLabel = isFocus || p.id === hoveredId;
                const uncertain = p.confidence != null && p.confidence < 0.5;
                const r = isFocus ? MAP_MARKER_RADIUS.focus : MAP_MARKER_RADIUS.normal;
                return (
                  <g key={p.id}>
                    <circle
                      cx={sx}
                      cy={sy}
                      r={r}
                      className={
                        uncertain
                          ? isFocus
                            ? "explorer-map__point--focus explorer-map__point--uncertain"
                            : "explorer-map__point explorer-map__point--uncertain"
                          : isFocus
                            ? "explorer-map__point--focus"
                            : "explorer-map__point"
                      }
                      strokeWidth={isFocus ? MAP_MARKER_RADIUS.stroke : undefined}
                      vectorEffect="non-scaling-stroke"
                      tabIndex={0}
                      role="button"
                      aria-label={p.display_name}
                      onPointerEnter={() => setHoveredId(p.id)}
                      onPointerLeave={() => setHoveredId((id) => (id === p.id ? null : id))}
                      onClick={() => {
                        setSelectedId(p.id);
                        void tabs.openPlaceTab(p.id, p.display_name);
                      }}
                      onKeyDown={(e) => {
                        if (e.key === "Enter" || e.key === " ") {
                          e.preventDefault();
                          setSelectedId(p.id);
                          void tabs.openPlaceTab(p.id, p.display_name);
                        }
                      }}
                    />
                    {showLabel && (
                      <text
                        x={sx + r + 4}
                        y={sy - 4}
                        className="explorer-map__marker-label"
                        style={{ fontSize: MAP_LABEL_PX }}
                      >
                        {p.display_name}
                      </text>
                    )}
                  </g>
                );
              })}
          </g>
        </svg>
      )}
      {!busy && points.length === 0 && (
        <p className="vf-muted">No geocoded places in the reference corpus.</p>
      )}
    </div>
  );
}