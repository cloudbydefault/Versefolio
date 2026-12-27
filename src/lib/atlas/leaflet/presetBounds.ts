import type { LatLngBoundsExpression } from "leaflet";
import type { AtlasPreset } from "../presets";
import { ATLAS_PRESETS } from "../presets";

export function presetLatLngBounds(p: AtlasPreset): LatLngBoundsExpression {
  return [
    [p.lat.min, p.lon.min],
    [p.lat.max, p.lon.max],
  ];
}

export function presetBoundsById(id: string): LatLngBoundsExpression {
  const p = ATLAS_PRESETS.find((x) => x.id === id) ?? ATLAS_PRESETS[0]!;
  return presetLatLngBounds(p);
}

export function boundsFromPlaces(
  places: { latitude: number; longitude: number }[],
  padDeg = 0.25,
): LatLngBoundsExpression | null {
  if (places.length === 0) return null;
  const lats = places.map((p) => p.latitude);
  const lons = places.map((p) => p.longitude);
  return [
    [Math.min(...lats) - padDeg, Math.min(...lons) - padDeg],
    [Math.max(...lats) + padDeg, Math.max(...lons) + padDeg],
  ];
}