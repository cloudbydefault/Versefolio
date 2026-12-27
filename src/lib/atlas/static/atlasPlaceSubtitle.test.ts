import { describe, expect, it } from "vitest";
import { atlasPlaceSubtitle, isSymbolicRomeBabylon } from "./atlasPlaceSubtitle";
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

describe("atlasPlaceSubtitle", () => {
  it("flags OpenBible Babylon near Rome as symbolic", () => {
    const babylon3 = p({
      display_name: "Babylon 3",
      latitude: 41.8922,
      longitude: 12.4852,
      place_type: "settlement, special",
    });
    expect(isSymbolicRomeBabylon(babylon3)).toBe(true);
    expect(atlasPlaceSubtitle(babylon3)).toMatch(/Rome/i);
    expect(atlasPlaceSubtitle(babylon3)).toMatch(/not Mesopotamia/i);
  });

  it("does not flag Mesopotamian Babylon", () => {
    const babylon = p({ display_name: "Babylon 1", latitude: 32.54, longitude: 44.42 });
    expect(isSymbolicRomeBabylon(babylon)).toBe(false);
  });
});