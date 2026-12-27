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
    const byGroup = new Map<string, ReferencePlaceMapPoint[]>();
    for (const place of bucket.places) {
      const gk = place.location_group_key;
      const list = byGroup.get(gk);
      if (list) list.push(place);
      else byGroup.set(gk, [place]);
    }
    const groups = [...byGroup.values()];
    if (groups.length === 1 && groups[0]!.length === 1) {
      out.push({
        kind: "place",
        place: groups[0]![0]!,
        sx: bucket.sx,
        sy: bucket.sy,
      });
      continue;
    }
    if (groups.length === 1 && groups[0]!.length > 1) {
      const rep = groups[0]!.reduce((a, b) =>
        (b.label_priority ?? 0) > (a.label_priority ?? 0) ? b : a,
      );
      out.push({
        kind: "cluster",
        id: `coloc:${rep.location_group_key}`,
        sx: bucket.sx,
        sy: bucket.sy,
        count: groups[0]!.length,
        places: groups[0]!,
      });
      continue;
    }
    out.push({
      kind: "cluster",
      id: key,
      sx: bucket.sx,
      sy: bucket.sy,
      count: groups.length,
      places: bucket.places,
    });
  }
  return out;
}

export function clusterCellSize(scale: number): number {
  if (scale >= 4.5) return 0;
  if (scale >= 3) return 16;
  if (scale >= 2) return 26;
  if (scale >= 1.25) return 36;
  if (scale >= 0.85) return 52;
  return 72;
}