export const PLACE_TYPE_FILTERS = [
  { id: "all", label: "All types" },
  { id: "city", label: "Cities & settlements" },
  { id: "region", label: "Regions" },
  { id: "mountain", label: "Mountains & hills" },
  { id: "water", label: "Rivers, seas & lakes" },
  { id: "other", label: "Other" },
] as const;

export type PlaceTypeFilterId = (typeof PLACE_TYPE_FILTERS)[number]["id"];

function tokens(placeType: string | null | undefined): string[] {
  return (placeType ?? "")
    .toLowerCase()
    .split(/[,;/]+/)
    .map((s) => s.trim())
    .filter(Boolean);
}

export function placeMatchesTypeFilter(
  placeType: string | null | undefined,
  filter: PlaceTypeFilterId,
): boolean {
  if (filter === "all") return true;
  const t = tokens(placeType);
  const blob = t.join(" ");
  switch (filter) {
    case "city":
      return /city|settlement|town|village|fort|camp/.test(blob);
    case "region":
      return /region|nation|country|territory|province|area|district/.test(blob);
    case "mountain":
      return /mountain|mount|hill|peak|ridge/.test(blob);
    case "water":
      return /sea|lake|river|water|gulf|bay|spring|well|brook|stream/.test(blob);
    case "other":
      return (
        !placeMatchesTypeFilter(placeType, "city") &&
        !placeMatchesTypeFilter(placeType, "region") &&
        !placeMatchesTypeFilter(placeType, "mountain") &&
        !placeMatchesTypeFilter(placeType, "water")
      );
    default:
      return true;
  }
}