import { describe, expect, it } from "vitest";
import { MAP_MARKER_RADIUS, mapLayerToScreen } from "./mapProjection";

describe("mapProjection", () => {
  it("maps layer coordinates to screen space", () => {
    const { sx, sy } = mapLayerToScreen(100, 200, 10, 20, 3);
    expect(sx).toBe(310);
    expect(sy).toBe(620);
  });

  it("keeps marker radii in screen pixels", () => {
    expect(MAP_MARKER_RADIUS.normal).toBeGreaterThanOrEqual(3);
    expect(MAP_MARKER_RADIUS.focus).toBeLessThanOrEqual(8);
  });
});