import { describe, expect, it } from "vitest";
import { ATLAS_PRESETS } from "../presets";
import { presetLatLngBounds } from "./presetBounds";

describe("leaflet preset bounds", () => {
  it("mesopotamia bounds span Babylon latitude", () => {
    const m = ATLAS_PRESETS.find((p) => p.id === "mesopotamia")!;
    const b = presetLatLngBounds(m) as [[number, number], [number, number]];
    expect(b[0][0]).toBeLessThanOrEqual(32.5);
    expect(b[1][0]).toBeGreaterThanOrEqual(32.5);
    expect(b[0][1]).toBeLessThanOrEqual(44.5);
    expect(b[1][1]).toBeGreaterThanOrEqual(44.5);
  });
});