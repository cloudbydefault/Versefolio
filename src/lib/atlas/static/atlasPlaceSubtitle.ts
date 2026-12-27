import type { ReferencePlaceMapPoint } from "../../../types";

const SOURCE_LABEL: Record<string, string> = {
  theographic: "Theographic",
  openbible_geocoding: "OpenBible",
  "stepbible-tipnr": "TIPNR",
};

/** Clarify numbered OpenBible rows (e.g. Babylon 2/3 near Rome vs Mesopotamian Babylon). */
export function isSymbolicRomeBabylon(
  place: Pick<ReferencePlaceMapPoint, "display_name" | "latitude" | "longitude">,
): boolean {
  if (!/^Babylon\s+\d+$/i.test(place.display_name.trim())) return false;
  return place.latitude > 40.5 && place.latitude < 43 && place.longitude > 11 && place.longitude < 15;
}

export function duplicateDisplayNames(places: ReferencePlaceMapPoint[]): Set<string> {
  const counts = new Map<string, number>();
  for (const p of places) {
    const key = p.display_name.trim().toLowerCase();
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  return new Set(
    [...counts.entries()].filter(([, n]) => n > 1).map(([name]) => name),
  );
}

/** Short parenthetical qualifier when the same display name appears on multiple records. */
export function atlasPlaceListQualifier(
  place: ReferencePlaceMapPoint,
  duplicatedLowerNames: Set<string>,
): string | null {
  if (!duplicatedLowerNames.has(place.display_name.trim().toLowerCase())) {
    return null;
  }
  if (isSymbolicRomeBabylon(place)) return "near Rome";
  const typeToken = place.place_type?.split(/[,;/]/)[0]?.trim();
  if (typeToken) return typeToken;
  return SOURCE_LABEL[place.source_dataset] ?? place.source_dataset ?? null;
}

export function atlasPlaceListLine(
  place: ReferencePlaceMapPoint,
  duplicatedLowerNames: Set<string>,
): string {
  const qualifier = atlasPlaceListQualifier(place, duplicatedLowerNames);
  return qualifier ? `${place.display_name} (${qualifier})` : place.display_name;
}

export function sourceDatasetLabel(dataset: string): string {
  return SOURCE_LABEL[dataset] ?? dataset;
}