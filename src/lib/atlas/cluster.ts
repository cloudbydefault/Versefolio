import type { ReferencePlaceMapPoint } from "../../types";

export type AtlasMarkerItem =
  | {
      kind: "place";
      place: ReferencePlaceMapPoint;
      sx: number;
      sy: number;
    }
  | {
      kind: "cluster";
      id: string;
      sx: number;
      sy: number;
      count: number;
      places: ReferencePlaceMapPoint[];
    };

/** Screen-space grid clustering; preserves distinct source records inside cluster list. */
export function clusterMapPoints(
  items: { place: ReferencePlaceMapPoint; sx: number; sy: number }[],
  cellPx: number,
): AtlasMarkerItem[] {
  if (cellPx < 8) {
    return items.map((i) => ({ kind: "place", ...i }));
  }
  const cells = new Map<string, { sx: number; sy: number; places: ReferencePlaceMapPoint[] }>();
  for (const { place, sx, sy } of items) {
    const cx = Math.floor(sx / cellPx);
    const cy = Math.floor(sy / cellPx);
    const key = `${cx}:${cy}`;
    const bucket = cells.get(key);
    if (!bucket) {
      cells.set(key, { sx, sy, places: [place] });
    } else {
      bucket.places.push(place);
      bucket.sx = (bucket.sx * (bucket.places.length - 1) + sx) / bucket.places.length;
      bucket.sy = (bucket.sy * (bucket.places.length - 1) + sy) / bucket.places.length;
    }
  }
  const out: AtlasMarkerItem[] = [];
  for (const [key, bucket] of cells) {
    if (bucket.places.length === 1) {
      out.push({
        kind: "place",
        place: bucket.places[0]!,
        sx: bucket.sx,
        sy: bucket.sy,
      });
    } else {
      out.push({
        kind: "cluster",
        id: key,
        sx: bucket.sx,
        sy: bucket.sy,
        count: bucket.places.length,
        places: bucket.places,
      });
    }
  }
  return out;
}

export function clusterCellSize(scale: number): number {
  if (scale >= 3.5) return 0;
  if (scale >= 2.2) return 22;
  if (scale >= 1.2) return 32;
  return 44;
}