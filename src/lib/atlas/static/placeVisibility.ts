import { placeLabelEligible } from "../labels";
import type { ReferencePlaceMapPoint } from "../../../types";
import type { PlaceOverlayMode, PlaceVisMode } from "./types";

export function filterPlacesForVisibility(
  places: ReferencePlaceMapPoint[],
  mode: PlaceVisMode,
  opts: {
    studyIds: Set<string>;
    selectedId: string | null;
    searchActive: boolean;
    labelScale: number;
  },
): ReferencePlaceMapPoint[] {
  if (opts.searchActive) return places;

  const keepSelected = (list: ReferencePlaceMapPoint[]) => {
    if (!opts.selectedId) return list;
    if (list.some((p) => p.id === opts.selectedId)) return list;
    const sel = places.find((p) => p.id === opts.selectedId);
    return sel ? [...list, sel] : list;
  };

  if (mode === "all") return places;

  if (mode === "study") {
    const study = places.filter((p) => opts.studyIds.has(p.id));
    if (study.length > 0) return keepSelected(study);
    return filterPlacesForVisibility(places, "major", opts);
  }

  const major = places.filter((p) =>
    placeLabelEligible(p, opts.labelScale, {
      selectedId: opts.selectedId,
      hoveredId: null,
      searchActive: false,
      studyIds: opts.studyIds,
    }),
  );
  return keepSelected(major);
}

export function filterPlacesForOverlay(
  places: ReferencePlaceMapPoint[],
  mode: PlaceOverlayMode,
  opts: {
    selectedIds: Set<string>;
    labelScale: number;
  },
): ReferencePlaceMapPoint[] {
  if (mode === "none") return [];
  const pool = places.filter((p) => !opts.selectedIds.has(p.id));
  if (mode === "all") return pool;
  return pool.filter((p) =>
    placeLabelEligible(p, opts.labelScale, {
      selectedId: null,
      hoveredId: null,
      searchActive: false,
      studyIds: new Set(),
    }),
  );
}