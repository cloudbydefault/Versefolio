import type { ReferencePlaceMapPoint } from "../../../types";
import type { StaticAtlasView } from "./types";
import { pickViewForSelection, pickViewForSinglePlace } from "./atlasSelectionNav";

/** Prefer the smallest view that contains the place (study maps win when bounds overlap). */
export function pickViewForPlace(
  place: Pick<ReferencePlaceMapPoint, "latitude" | "longitude">,
  views: StaticAtlasView[],
): StaticAtlasView {
  return pickViewForSinglePlace(place, views);
}

export function pickViewForPlaces(
  places: ReferencePlaceMapPoint[],
  views: StaticAtlasView[],
): StaticAtlasView | null {
  if (places.length === 0) return null;
  return pickViewForSelection(places, views).view;
}

export function pickViewById(views: StaticAtlasView[], id: string): StaticAtlasView {
  return views.find((v) => v.id === id) ?? views[0]!;
}