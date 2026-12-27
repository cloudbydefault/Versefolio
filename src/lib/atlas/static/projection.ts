import type { StaticAtlasBounds } from "./types";

/** Percent position (0–100) on the static map image for WGS84 lon/lat. */
export function latLonToPercent(
  latitude: number,
  longitude: number,
  bounds: StaticAtlasBounds,
): { leftPct: number; topPct: number } {
  const leftPct = ((longitude - bounds.west) / (bounds.east - bounds.west)) * 100;
  const topPct = ((bounds.north - latitude) / (bounds.north - bounds.south)) * 100;
  return { leftPct, topPct };
}

export function pointInBounds(
  latitude: number,
  longitude: number,
  bounds: StaticAtlasBounds,
): boolean {
  return (
    longitude >= bounds.west &&
    longitude <= bounds.east &&
    latitude >= bounds.south &&
    latitude <= bounds.north
  );
}

export function boundsArea(bounds: StaticAtlasBounds): number {
  return (bounds.east - bounds.west) * (bounds.north - bounds.south);
}