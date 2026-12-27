import type { ReferencePlaceMapPoint } from "../../../types";

const SOURCE_LABEL: Record<string, string> = {
  theographic: "Theographic",
  openbible_geocoding: "OpenBible",
  "stepbible-tipnr": "TIPNR",
};

/** Clarify numbered OpenBible rows (e.g. Babylon 2/3 near Rome vs Mesopotamian Babylon). */
export function isSymbolicRomeBabylon(place: Pick<ReferencePlaceMapPoint, "display_name" | "latitude" | "longitude">): boolean {
  if (!/^Babylon\s+\d+$/i.test(place.display_name.trim())) return false;
  return place.latitude > 40.5 && place.latitude < 43 && place.longitude > 11 && place.longitude < 15;
}

export function atlasPlaceSubtitle(place: ReferencePlaceMapPoint): string | null {
  if (isSymbolicRomeBabylon(place)) {
    return "OpenBible identification near Rome (symbolic “Babylon”, not Mesopotamia)";
  }

  const desc = place.description?.trim();
  if (desc) {
    return desc.length > 96 ? `${desc.slice(0, 93)}…` : desc;
  }

  const parts: string[] = [];
  const pt = place.place_type?.trim();
  if (pt) parts.push(pt);
  const src = SOURCE_LABEL[place.source_dataset] ?? place.source_dataset;
  if (src) parts.push(src);
  if (place.scripture_ref_count > 0) {
    parts.push(`${place.scripture_ref_count} Scripture ref${place.scripture_ref_count === 1 ? "" : "s"}`);
  }
  const lat = place.latitude;
  const lon = place.longitude;
  parts.push(`${lat.toFixed(2)}°, ${lon.toFixed(2)}°`);
  return parts.length > 0 ? parts.join(" · ") : null;
}

export function atlasPlaceListLabel(place: ReferencePlaceMapPoint): { title: string; subtitle: string | null } {
  return {
    title: place.display_name,
    subtitle: atlasPlaceSubtitle(place),
  };
}