import type { ReferencePlaceMapPoint } from "../../../types";
import type { StaticAtlasView } from "./types";
import { boundsArea, pointInBounds } from "./projection";

/** Prefer the smallest regional view that contains the place (excludes duplicate world if regional fits). */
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
  return containing.reduce((a, b) => (boundsArea(a.bounds) <= boundsArea(b.bounds) ? a : b));
}

export function pickViewById(views: StaticAtlasView[], id: string): StaticAtlasView {
  return views.find((v) => v.id === id) ?? views[0]!;
}