import type { FeatureCollection, Geometry } from "geojson";
import L from "leaflet";
import "leaflet.markercluster";
import "leaflet/dist/leaflet.css";
import "leaflet.markercluster/dist/MarkerCluster.css";
import "leaflet.markercluster/dist/MarkerCluster.Default.css";
import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../../../api/client";
import { layoutScreenLabels } from "../../../lib/atlas/atlasScreenLabels";
import type { LabelBox } from "../../../lib/atlas/labels";
import { placeLabelEligible } from "../../../lib/atlas/labels";
import { ATLAS_LAYER_URLS, REGION_DETAIL_MIN_ZOOM } from "../../../lib/atlas/leaflet/atlasLayerUrls";
import { readAtlasPaint } from "../../../lib/atlas/leaflet/atlasPaint";
import {
  boundsFromPlaces,
  presetBoundsById,
} from "../../../lib/atlas/leaflet/presetBounds";
import { ATLAS_PRESETS } from "../../../lib/atlas/presets";
import type { ReferencePlaceMapPoint } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { MapPlacePanel } from "./MapPlacePanel";

const GEO_HYDRO_LABEL_PX = 12;
const GEO_REGION_LABEL_PX = 13;
type App = ReturnType<typeof useVersefolioApp>;

type OverlayLayers = {
  hydroLabels: FeatureCollection<Geometry>;
  biblicalRegions: FeatureCollection<Geometry>;
};

type LayerVis = {
  hydro: boolean;
  places: boolean;
  placeNames: boolean;
  regions: boolean;
  uncertain: boolean;
};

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
  const containerRef = useRef<HTMLDivElement>(null);
  const mapHostRef = useRef<HTMLDivElement>(null);
  const mapRef = useRef<L.Map | null>(null);
  const clusterRef = useRef<L.MarkerClusterGroup | null>(null);
  const worldGroupRef = useRef<L.LayerGroup | null>(null);
  const regionGroupRef = useRef<L.LayerGroup | null>(null);
  const geoLayersRef = useRef<Partial<Record<string, L.GeoJSON>>>({});
  const hydroLayerRef = useRef<L.LayerGroup | null>(null);
  const regionLabelLayerRef = useRef<L.LayerGroup | null>(null);

  const [points, setPoints] = useState<ReferencePlaceMapPoint[]>([]);
  const [overlays, setOverlays] = useState<OverlayLayers | null>(null);
  const [busy, setBusy] = useState(true);
  const [search, setSearch] = useState("");
  const [searchHits, setSearchHits] = useState<ReferencePlaceMapPoint[] | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(focusPlaceId ?? null);
  const [studyPlaceIds, setStudyPlaceIds] = useState<Set<string>>(new Set());
  const [layerVis, setLayerVis] = useState<LayerVis>({
    hydro: true,
    places: true,
    placeNames: true,
    regions: true,
    uncertain: true,
  });
  const [fullscreen, setFullscreen] = useState(false);

  const layerVisRef = useRef(layerVis);
  layerVisRef.current = layerVis;
  const pointsRef = useRef(points);
  pointsRef.current = points;
  const searchHitsRef = useRef(searchHits);
  searchHitsRef.current = searchHits;
  const selectedRef = useRef(selectedId);
  selectedRef.current = selectedId;
  const studyRef = useRef(studyPlaceIds);
  studyRef.current = studyPlaceIds;
  const overlaysRef = useRef(overlays);
  overlaysRef.current = overlays;

  const fitPreset = useCallback((presetId: string) => {
    const map = mapRef.current;
    if (!map) return;
    map.fitBounds(presetBoundsById(presetId), { padding: [28, 28], maxZoom: 10 });
  }, []);

  const fitPlaces = useCallback((list: ReferencePlaceMapPoint[]) => {
    const map = mapRef.current;
    if (!map || list.length === 0) return;
    const b = boundsFromPlaces(list, list.length === 1 ? 0.35 : 0.2);
    if (!b) return;
    map.fitBounds(b, { padding: [32, 32], maxZoom: list.length === 1 ? 11 : 12 });
  }, []);

  useEffect(() => {
    if (placesOverride) setPoints(placesOverride);
  }, [placesOverride]);

  useEffect(() => {
    void Promise.all([
      placesOverride
        ? Promise.resolve(placesOverride)
        : api.referencePlacesMapPoints(1500),
      fetch("/map/MANIFEST.json")
        .then((r) => (r.ok ? r.json() : null))
        .catch(() => null),
      fetch(ATLAS_LAYER_URLS.hydroLabels).then((r) =>
        r.ok ? r.json() : { type: "FeatureCollection", features: [] },
      ),
      fetch(ATLAS_LAYER_URLS.biblicalRegions).then((r) =>
        r.ok ? r.json() : { type: "FeatureCollection", features: [] },
      ),
    ]).then(([rows, _manifest, hydro, regions]) => {
      if (!placesOverride) setPoints(rows);
      setOverlays({ hydroLabels: hydro, biblicalRegions: regions });
      setBusy(false);
    });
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

  const refreshGeoLabels = useCallback(() => {
    const map = mapRef.current;
    const overlaysData = overlaysRef.current;
    if (!map || !overlaysData) return;
    hydroLayerRef.current?.clearLayers();
    regionLabelLayerRef.current?.clearLayers();
    const z = map.getZoom();
    const lv = layerVisRef.current;
    if (!lv.hydro && !lv.regions) return;

    const placed: LabelBox[] = [];
    const positions = new Map<string, { sx: number; sy: number }>();
    const candidates: Parameters<typeof layoutScreenLabels>[0] = [];

    const addCandidates = (
      fc: FeatureCollection<Geometry>,
      prefix: string,
      minZoom: number,
      fontSize: number,
      className: string,
      priority: number,
    ) => {
      if (z < minZoom) return;
      fc.features.forEach((f, i) => {
        if (f.geometry?.type !== "Point") return;
        const [lon, lat] = f.geometry.coordinates as [number, number];
        const pt = map.latLngToContainerPoint([lat, lon]);
        const size = map.getSize();
        if (pt.x < -40 || pt.y < -20 || pt.x > size.x + 40 || pt.y > size.y + 20) return;
        const name = (f.properties as { name?: string })?.name ?? "";
        if (!name) return;
        const id = `${prefix}:${i}`;
        positions.set(id, { sx: pt.x, sy: pt.y });
        candidates.push({ id, text: name, priority, fontSize, className });
      });
    };

    if (lv.hydro) addCandidates(overlaysData.hydroLabels, "hydro", 4, GEO_HYDRO_LABEL_PX, "atlas-map__hydro-label", 28);
    if (lv.regions) addCandidates(overlaysData.biblicalRegions, "region", 6, GEO_REGION_LABEL_PX, "atlas-map__region-label", 22);

    const labels = layoutScreenLabels(candidates, positions, placed, {
      offsetX: 0,
      offsetY: 4,
      maxLabels: 12,
    });

    const placeAt = (fc: FeatureCollection<Geometry>, prefix: string, layer: L.LayerGroup | null) => {
      for (const lbl of labels.filter((l) => l.id.startsWith(`${prefix}:`))) {
        const idx = Number(lbl.id.slice(prefix.length + 1));
        const f = fc.features[idx];
        if (f?.geometry?.type !== "Point") continue;
        const [lon, lat] = f.geometry.coordinates as [number, number];
        const icon = L.divIcon({
          className: `atlas-leaflet-geo-label ${lbl.className}`,
          html: `<span style="font-size:${lbl.fontSize}px">${lbl.text}</span>`,
          iconSize: [0, 0],
        });
        L.marker([lat, lon], { icon, interactive: false }).addTo(layer!);
      }
    };
    if (lv.hydro) placeAt(overlaysData.hydroLabels, "hydro", hydroLayerRef.current);
    if (lv.regions) placeAt(overlaysData.biblicalRegions, "region", regionLabelLayerRef.current);
  }, []);

  const applyBasemapDetail = useCallback((map: L.Map) => {
    const z = map.getZoom();
    const world = worldGroupRef.current;
    const region = regionGroupRef.current;
    if (!world || !region) return;
    if (z >= REGION_DETAIL_MIN_ZOOM) {
      if (!map.hasLayer(region)) region.addTo(map);
      if (map.hasLayer(world)) map.removeLayer(world);
    } else {
      if (!map.hasLayer(world)) world.addTo(map);
      if (map.hasLayer(region)) map.removeLayer(region);
    }
  }, []);

  const restyleLayers = useCallback(() => {
    const paint = readAtlasPaint();
    const kinds: Record<string, "ocean" | "land" | "lake" | "river" | "coast"> = {
      worldOcean: "ocean",
      worldLand: "land",
      worldLakes: "lake",
      worldRivers: "river",
      regionOcean: "ocean",
      regionLand: "land",
      regionLakes: "lake",
      regionRivers: "river",
      regionCoast: "coast",
    };
    for (const [key, layer] of Object.entries(geoLayersRef.current)) {
      const kind = kinds[key];
      if (kind && layer) layer.setStyle(styleForKind(kind, paint));
    }
    const map = mapRef.current;
    if (map) map.getContainer().style.background = paint.ocean;
  }, []);

  const syncHydroVectors = useCallback(() => {
    const lv = layerVisRef.current;
    const paint = readAtlasPaint();
    const keys: Record<string, "lake" | "river" | "coast"> = {
      worldLakes: "lake",
      worldRivers: "river",
      regionLakes: "lake",
      regionRivers: "river",
      regionCoast: "coast",
    };
    for (const [key, kind] of Object.entries(keys)) {
      const layer = geoLayersRef.current[key];
      if (!layer) continue;
      const style = lv.hydro
        ? styleForKind(kind, paint)
        : { opacity: 0, fillOpacity: 0, weight: 0, stroke: false };
      layer.setStyle(style);
    }
  }, []);

  const rebuildMarkers = useCallback(() => {
    const map = mapRef.current;
    const cluster = clusterRef.current;
    if (!map || !cluster) return;
    cluster.clearLayers();
    const lv = layerVisRef.current;
    if (!lv.places) return;

    const base = searchHitsRef.current ?? pointsRef.current;
    const src = base.filter((p) => lv.uncertain || p.confidence == null || p.confidence >= 0.5);

    for (const place of src) {
      const isFocus = place.id === selectedRef.current;
      const isStudy = studyRef.current.has(place.id);
      const uncertain = place.confidence != null && place.confidence < 0.5;
      const marker = L.circleMarker([place.latitude, place.longitude], {
        radius: isFocus ? 7 : 5,
        color: isFocus ? "#ffffff" : isStudy ? "#6aaed4" : "#ffffff",
        weight: isFocus ? 2 : 1,
        fillColor: "#c9a227",
        fillOpacity: uncertain ? 0.5 : 0.9,
        className: uncertain ? "atlas-leaflet-marker--uncertain" : "",
      });
      marker.on("click", () => setSelectedId(place.id));
      if (lv.placeNames) {
        const z = map.getZoom();
        const showName =
          isFocus ||
          isStudy ||
          placeLabelEligible(place, z / 4, {
            selectedId: selectedRef.current,
            hoveredId: null,
            searchActive: searchHitsRef.current != null,
            studyIds: studyRef.current,
          });
        if (showName) {
          marker.bindTooltip(place.display_name, {
            permanent: z >= 8 || isFocus,
            direction: "top",
            className: "atlas-leaflet-place-tooltip",
            opacity: 0.95,
          });
        }
      }
      cluster.addLayer(marker);
    }
  }, []);

  useEffect(() => {
    if (busy || !mapHostRef.current || mapRef.current) return;

    const map = L.map(mapHostRef.current, {
      zoomControl: false,
      attributionControl: false,
      minZoom: 3,
      maxZoom: 12,
      zoomSnap: 0.25,
      zoomDelta: 0.5,
      wheelPxPerZoomLevel: 90,
    });

    L.control.zoom({ position: "topright" }).addTo(map);
    L.control.scale({ imperial: false, metric: true, position: "bottomleft" }).addTo(map);
    L.control
      .attribution({ position: "bottomright", prefix: false })
      .addAttribution("Basemap © Natural Earth (physical vectors, offline)")
      .addTo(map);

    const cluster = L.markerClusterGroup({
      maxClusterRadius: 46,
      disableClusteringAtZoom: 11,
      spiderfyOnMaxZoom: true,
      showCoverageOnHover: false,
      zoomToBoundsOnClick: true,
      spiderfyDistanceMultiplier: 1.6,
      iconCreateFunction: (cl) =>
        L.divIcon({
          html: `<span>${cl.getChildCount()}</span>`,
          className: "atlas-leaflet-cluster",
          iconSize: L.point(36, 36),
        }),
    });
    cluster.addTo(map);
    clusterRef.current = cluster;

    const worldGroup = L.layerGroup();
    const regionGroup = L.layerGroup();
    worldGroupRef.current = worldGroup;
    regionGroupRef.current = regionGroup;

    hydroLayerRef.current = L.layerGroup().addTo(map);
    regionLabelLayerRef.current = L.layerGroup().addTo(map);

    const paint = readAtlasPaint();
    map.getContainer().style.background = paint.ocean;

    const loadGeo = async (
      key: string,
      url: string,
      kind: Parameters<typeof styleForKind>[0],
      target: L.LayerGroup,
    ) => {
      const res = await fetch(url);
      if (!res.ok) return;
      const data = await res.json();
      const layer = L.geoJSON(data, {
        style: styleForKind(kind, paint),
        interactive: false,
      });
      layer.addTo(target);
      geoLayersRef.current[key] = layer;
    };

    void (async () => {
      await Promise.all([
        loadGeo("worldOcean", ATLAS_LAYER_URLS.world.ocean, "ocean", worldGroup),
        loadGeo("worldLand", ATLAS_LAYER_URLS.world.land, "land", worldGroup),
        loadGeo("worldLakes", ATLAS_LAYER_URLS.world.lakesOnly, "lake", worldGroup),
        loadGeo("worldRivers", ATLAS_LAYER_URLS.world.rivers, "river", worldGroup),
        loadGeo("regionOcean", ATLAS_LAYER_URLS.region.ocean, "ocean", regionGroup),
        loadGeo("regionLand", ATLAS_LAYER_URLS.region.land, "land", regionGroup),
        loadGeo("regionLakes", ATLAS_LAYER_URLS.region.lakes, "lake", regionGroup),
        loadGeo("regionRivers", ATLAS_LAYER_URLS.region.rivers, "river", regionGroup),
        loadGeo("regionCoast", ATLAS_LAYER_URLS.region.coast, "coast", regionGroup),
      ]);
      worldGroup.addTo(map);
      applyBasemapDetail(map);
      map.fitBounds(presetBoundsById("world"), { padding: [20, 20] });
    })();

    const onViewChange = () => {
      applyBasemapDetail(map);
      syncHydroVectors();
      refreshGeoLabels();
      rebuildMarkers();
    };
    map.on("moveend", onViewChange);
    map.on("zoomend", onViewChange);

    mapRef.current = map;
    const ro = new ResizeObserver(() => {
      map.invalidateSize({ animate: false });
    });
    if (mapHostRef.current) ro.observe(mapHostRef.current);

    return () => {
      ro.disconnect();
      map.off("moveend", onViewChange);
      map.off("zoomend", onViewChange);
      map.remove();
      mapRef.current = null;
      clusterRef.current = null;
      worldGroupRef.current = null;
      regionGroupRef.current = null;
      geoLayersRef.current = {};
    };
  }, [busy, applyBasemapDetail, syncHydroVectors, refreshGeoLabels, rebuildMarkers]);

  useEffect(() => {
    if (!focusPlaceId || busy) return;
    const p = points.find((x) => x.id === focusPlaceId);
    if (p) fitPlaces([p]);
  }, [focusPlaceId, busy, points, fitPlaces]);

  useEffect(() => {
    rebuildMarkers();
    syncHydroVectors();
  }, [points, searchHits, layerVis, selectedId, studyPlaceIds, rebuildMarkers, syncHydroVectors]);

  useEffect(() => {
    refreshGeoLabels();
    rebuildMarkers();
  }, [overlays, layerVis, refreshGeoLabels, rebuildMarkers]);

  useEffect(() => {
    const obs = new MutationObserver(() => restyleLayers());
    obs.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    restyleLayers();
    return () => obs.disconnect();
  }, [restyleLayers]);

  const displayPoints = searchHits ?? points;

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

  const zoomIn = () => mapRef.current?.zoomIn();
  const zoomOut = () => mapRef.current?.zoomOut();

  return (
    <div ref={containerRef} className={`biblical-atlas ${fullscreen ? "biblical-atlas--fullscreen" : ""}`}>
      <p className="vf-muted vf-small biblical-atlas__hint">
        Offline Biblical Atlas (Leaflet + Natural Earth vectors). Place markers from the reference corpus;
        not ancient borders.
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
          <button type="button" className="vf-btn vf-btn--ghost" onClick={zoomIn}>
            Zoom in
          </button>
          <button type="button" className="vf-btn vf-btn--ghost" onClick={zoomOut}>
            Zoom out
          </button>
          <button type="button" className="vf-btn vf-btn--ghost" onClick={() => fitPreset("world")}>
            Reset
          </button>
          <button
            type="button"
            className="vf-btn vf-btn--ghost"
            onClick={() => fitPlaces(displayPoints.slice(0, 120))}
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
            if (e.target.value) fitPreset(e.target.value);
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
          <div ref={mapHostRef} className="biblical-atlas__leaflet" aria-label="Biblical atlas map" />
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
              if (p) fitPlaces([p]);
            }}
          />
        )}
      </div>
    </div>
  );
}

function styleForKind(
  kind: "ocean" | "land" | "lake" | "river" | "coast",
  paint: ReturnType<typeof readAtlasPaint>,
): L.PathOptions {
  switch (kind) {
    case "ocean":
      return { fillColor: paint.ocean, fillOpacity: 1, stroke: false };
    case "land":
      return {
        fillColor: paint.land,
        fillOpacity: 1,
        color: paint.coast,
        weight: 0.6,
        opacity: 0.9,
      };
    case "lake":
      return { fillColor: paint.water, fillOpacity: 0.95, stroke: false };
    case "river":
      return { color: paint.water, weight: 1.2, opacity: 0.85 };
    case "coast":
      return { color: paint.coast, weight: 0.7, opacity: 0.7 };
    default:
      return {};
  }
}