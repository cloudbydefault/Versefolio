import type { ReferenceSearchHit } from "../types";

export function filterReferenceSearchHits(
  hits: ReferenceSearchHit[],
  kinds?: string[],
): ReferenceSearchHit[] {
  if (!kinds?.length) return hits;
  const set = new Set(kinds);
  return hits.filter((h) => set.has(h.entity_kind));
}

export function explorerSearchKindsForSubview(
  subview: "people" | "places" | "maps" | "timeline" | "search",
): string[] | undefined {
  switch (subview) {
    case "people":
      return ["person"];
    case "places":
    case "maps":
      return ["place"];
    case "timeline":
      return ["event"];
    default:
      return undefined;
  }
}