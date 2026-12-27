import type { ReferencePlaceMapPoint } from "../../../types";
import type { MarkerStack } from "./coalesceMarkers";
import { latLonToPercent } from "./projection";
import type { StaticAtlasBounds } from "./types";

/** Group markers by screen-pixel proximity on the current map canvas (coordinates unchanged). */
export function clusterPlacesByScreenProximity(
  places: ReferencePlaceMapPoint[],
  bounds: StaticAtlasBounds,
  canvasWidth: number,
  canvasHeight: number,
  radiusPx: number,
): MarkerStack[] {
  if (places.length === 0 || canvasWidth <= 0 || canvasHeight <= 0) return [];

  const sorted = [...places].sort((a, b) => b.label_priority - a.label_priority);
  const clusters: { places: ReferencePlaceMapPoint[]; x: number; y: number }[] = [];

  for (const place of sorted) {
    const { leftPct, topPct } = latLonToPercent(place.latitude, place.longitude, bounds);
    const x = (leftPct / 100) * canvasWidth;
    const y = (topPct / 100) * canvasHeight;
    let hit: (typeof clusters)[0] | undefined;
    const r2 = radiusPx * radiusPx;
    for (const c of clusters) {
      const dx = c.x - x;
      const dy = c.y - y;
      if (dx * dx + dy * dy <= r2) {
        hit = c;
        break;
      }
    }
    if (hit) hit.places.push(place);
    else clusters.push({ places: [place], x, y });
  }

  return clusters.map((c, i) => {
    const anchor = c.places[0]!;
    return {
      key: `px:${i}:${anchor.id}`,
      latitude: anchor.latitude,
      longitude: anchor.longitude,
      places: c.places,
    };
  });
}

export function clusterRadiusForZoom(zoomPercent: number, viewTier?: string): number {
  const base = viewTier === "study" ? 22 : 28;
  if (zoomPercent <= 100) return base;
  if (zoomPercent >= 600) return base * 0.55;
  return base * (1 - (zoomPercent - 100) / 900 * 0.45);
}