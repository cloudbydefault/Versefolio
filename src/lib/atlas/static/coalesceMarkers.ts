import type { ReferencePlaceMapPoint } from "../../../types";

export type MarkerStack = {
  key: string;
  latitude: number;
  longitude: number;
  places: ReferencePlaceMapPoint[];
};

/** Group markers that share coordinates (or source location_group_key) without altering positions. */
export function stackPlaceMarkers(places: ReferencePlaceMapPoint[]): MarkerStack[] {
  const byKey = new Map<string, ReferencePlaceMapPoint[]>();
  for (const p of places) {
    const key = p.location_group_key?.trim()
      ? `g:${p.location_group_key}`
      : `c:${p.latitude.toFixed(5)},${p.longitude.toFixed(5)}`;
    const list = byKey.get(key);
    if (list) list.push(p);
    else byKey.set(key, [p]);
  }
  return [...byKey.entries()].map(([key, group]) => ({
    key,
    latitude: group[0]!.latitude,
    longitude: group[0]!.longitude,
    places: group,
  }));
}