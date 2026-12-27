import { describe, expect, it } from "vitest";
import { canvasSize, nextZoomLevel, scrollForZoomAroundCenter } from "./viewportZoom";

describe("viewportZoom", () => {
  it("steps through fixed zoom levels", () => {
    expect(nextZoomLevel(100, 1)).toBe(150);
    expect(nextZoomLevel(150, 1)).toBe(200);
    expect(nextZoomLevel(300, 1)).toBe(300);
    expect(nextZoomLevel(100, -1)).toBe(100);
  });

  it("keeps viewport center stable when zooming in", () => {
    const baseW = 1600;
    const baseH = 900;
    const vpW = 800;
    const vpH = 450;
    const oldZoom = 100;
    const scrolled = scrollForZoomAroundCenter(
      vpW,
      vpH,
      400,
      225,
      baseW,
      baseH,
      oldZoom,
      200,
    );
    const centerX = scrolled.scrollLeft + vpW / 2;
    const centerY = scrolled.scrollTop + vpH / 2;
    const { width, height } = canvasSize(baseW, baseH, 200);
    expect(centerX / width).toBeCloseTo((400 + vpW / 2) / baseW, 2);
    expect(centerY / height).toBeCloseTo((225 + vpH / 2) / baseH, 2);
  });
});