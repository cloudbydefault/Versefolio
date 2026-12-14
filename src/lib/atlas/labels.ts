import type { ReferencePlaceMapPoint } from "../../types";

export type LabelBox = { x: number; y: number; w: number; h: number };

export function minScaleForPlaceLabels(scale: number): boolean {
  return scale >= 1.05;
}

export function placeLabelEligible(
  place: ReferencePlaceMapPoint,
  scale: number,
  opts: {
    selectedId: string | null;
    hoveredId: string | null;
    searchActive: boolean;
    studyIds: Set<string>;
  },
): boolean {
  if (place.id === opts.selectedId || place.id === opts.hoveredId || opts.studyIds.has(place.id)) {
    return true;
  }
  if (opts.searchActive) return true;
  if (scale < 1.05) return place.label_priority >= 95;
  if (scale < 1.8) return place.label_priority >= 82;
  if (scale < 2.8) return place.label_priority >= 55;
  return place.label_priority >= 35;
}

export function collides(box: LabelBox, placed: LabelBox[]): boolean {
  return placed.some(
    (p) =>
      box.x < p.x + p.w &&
      box.x + box.w > p.x &&
      box.y < p.y + p.h &&
      box.y + box.h > p.y,
  );
}

export function sortPlacesForLabels(places: ReferencePlaceMapPoint[]): ReferencePlaceMapPoint[] {
  return [...places].sort((a, b) => b.label_priority - a.label_priority);
}