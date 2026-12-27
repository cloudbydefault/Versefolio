import { geoEquirectangular } from "d3-geo";
import { describe, expect, it } from "vitest";
import { presetBounds, viewTransformForBounds } from "./atlasViewTransform";
import { ATLAS_PRESETS } from "./presets";

describe("atlasViewTransform", () => {
  it("frames Israel preset within the viewport", () => {
    const projection = geoEquirectangular().fitSize([920, 520], { type: "Sphere" });
    const israel = ATLAS_PRESETS.find((p) => p.id === "israel")!;
    const { scale, tx, ty } = viewTransformForBounds(
      projection,
      presetBounds(israel),
      920,
      520,
      16,
    );
    expect(scale).toBeGreaterThan(2);
    expect(Number.isFinite(tx) && Number.isFinite(ty)).toBe(true);
  });
});