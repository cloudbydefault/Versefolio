import type { GeoProjection } from "d3-geo";
import type { AtlasPreset } from "./presets";

export type LonLatBounds = {
  minLon: number;
  maxLon: number;
  minLat: number;
  maxLat: number;
};

export function presetBounds(p: AtlasPreset): LonLatBounds {
  return { minLon: p.lon.min, maxLon: p.lon.max, minLat: p.lat.min, maxLat: p.lat.max };
}

/** Pan/zoom so geographic bounds fit in the SVG viewBox (layer coordinates). */
export function viewTransformForBounds(
  projection: GeoProjection,
  bounds: LonLatBounds,
  mapW: number,
  mapH: number,
  pad: number,
): { scale: number; tx: number; ty: number } {
  const corners: [number, number][] = [
    [bounds.minLon, bounds.minLat],
    [bounds.maxLon, bounds.minLat],
    [bounds.maxLon, bounds.maxLat],
    [bounds.minLon, bounds.maxLat],
  ];
  const projected = corners.map(([lon, lat]) => projection([lon, lat]) ?? [0, 0]);
  const xs = projected.map(([x]) => x);
  const ys = projected.map(([, y]) => y);
  const minX = Math.min(...xs);
  const maxX = Math.max(...xs);
  const minY = Math.min(...ys);
  const maxY = Math.max(...ys);
  const bw = Math.max(1, maxX - minX);
  const bh = Math.max(1, maxY - minY);
  const scale = Math.min((mapW - pad * 2) / bw, (mapH - pad * 2) / bh);
  const cx = (minX + maxX) / 2;
  const cy = (minY + maxY) / 2;
  return {
    scale,
    tx: mapW / 2 - cx * scale,
    ty: mapH / 2 - cy * scale,
  };
}

export function lonLatToLayer(
  projection: GeoProjection,
  lon: number,
  lat: number,
): { x: number; y: number } {
  const [x, y] = projection([lon, lat]) ?? [0, 0];
  return { x, y };
}

export function layerToScreen(
  x: number,
  y: number,
  tx: number,
  ty: number,
  scale: number,
): { sx: number; sy: number } {
  return { sx: tx + x * scale, sy: ty + y * scale };
}