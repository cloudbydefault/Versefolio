import { describe, expect, it } from "vitest";
import {
  atlasPlaceListLine,
  atlasPlaceListQualifier,
  duplicateDisplayNames,
  isSymbolicRomeBabylon,
} from "./atlasPlaceSubtitle";
import type { ReferencePlaceMapPoint } from "../../../types";

const p = (partial: Partial<ReferencePlaceMapPoint>): ReferencePlaceMapPoint => ({
  id: "x",
  display_name: "Test",
  latitude: 0,
  longitude: 0,
  source_dataset: "openbible_geocoding",
  scripture_ref_count: 1,
  label_priority: 1,
  location_group_key: "0,0",
  ...partial,
});

describe("atlasPlaceListLabel", () => {
  it("flags OpenBible Babylon near Rome", () => {
    const babylon3 = p({
      display_name: "Babylon 3",
      latitude: 41.8922,
      longitude: 12.4852,
      place_type: "settlement, special",
    });
    expect(isSymbolicRomeBabylon(babylon3)).toBe(true);
    const dups = duplicateDisplayNames([babylon3, p({ id: "y", display_name: "Babylon 3" })]);
    expect(atlasPlaceListQualifier(babylon3, dups)).toBe("near Rome");
  });

  it("omits qualifiers for unique names", () => {
    const jerusalem = p({ display_name: "Jerusalem", id: "j" });
    const dups = duplicateDisplayNames([jerusalem]);
    expect(atlasPlaceListLine(jerusalem, dups)).toBe("Jerusalem");
  });

  it("adds a short qualifier only for duplicate display names", () => {
    const a = p({ id: "a", display_name: "Babylon", source_dataset: "theographic", place_type: "City" });
    const b = p({ id: "b", display_name: "Babylon", source_dataset: "openbible_geocoding" });
    const dups = duplicateDisplayNames([a, b]);
    expect(atlasPlaceListLine(a, dups)).toBe("Babylon (City)");
    expect(atlasPlaceListLine(b, dups)).toBe("Babylon (OpenBible)");
  });
});