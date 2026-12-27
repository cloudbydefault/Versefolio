import type { ReferencePlaceMapPoint } from "../../../types";
import type { StaticAtlasView } from "./types";
import { boundsArea, pointInBounds } from "./projection";

function smallestContaining(
  containing: StaticAtlasView[],
  preferTier?: "study" | "overview",
): StaticAtlasView {
  let pool = containing;
  if (preferTier) {
    const tiered = containing.filter((v) => (v.tier ?? "overview") === preferTier);
    if (tiered.length > 0) pool = tiered;
  }
  return pool.reduce((a, b) => (boundsArea(a.bounds) <= boundsArea(b.bounds) ? a : b));
}

/** Prefer the smallest view that contains the place (study maps win when bounds overlap). */
export function pickViewForPlace(
  place: Pick<ReferencePlaceMapPoint, "latitude" | "longitude">,
  views: StaticAtlasView[],
): StaticAtlasView {
  const containing = views.filter((v) =>
    pointInBounds(place.latitude, place.longitude, v.bounds),
  );
  if (containing.length === 0) {
    return views.find((v) => v.id === "world") ?? views[0]!;
  }
  const hasStudy = containing.some((v) => v.tier === "study");
  return smallestContaining(containing, hasStudy ? "study" : undefined);
}

export function pickViewForPlaces(
  places: Pick<ReferencePlaceMapPoint, "latitude" | "longitude">[],
  views: StaticAtlasView[],
): StaticAtlasView | null {
  if (places.length === 0) return null;
  if (places.length === 1) return pickViewForPlace(places[0]!, views);
  const lats = places.map((p) => p.latitude);
  const lons = places.map((p) => p.longitude);
  const pad = 0.02;
  const bbox = {
    south: Math.min(...lats) - pad,
    north: Math.max(...lats) + pad,
    west: Math.min(...lons) - pad,
    east: Math.max(...lons) + pad,
  };
  const containing = views.filter(
    (v) =>
      bbox.west >= v.bounds.west &&
      bbox.east <= v.bounds.east &&
      bbox.south >= v.bounds.south &&
      bbox.north <= v.bounds.north,
  );
  if (containing.length === 0) {
    return pickViewForPlace(places[0]!, views);
  }
  const hasStudy = containing.some((v) => v.tier === "study");
  return smallestContaining(containing, hasStudy ? "study" : undefined);
}

export function pickViewById(views: StaticAtlasView[], id: string): StaticAtlasView {
  return views.find((v) => v.id === id) ?? views[0]!;
}