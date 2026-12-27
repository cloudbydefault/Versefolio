import { describe, expect, it } from "vitest";
import {
  displayCanvasSize,
  fitScale,
  nextZoomLevel,
  resolveViewportDimensions,
  scrollForZoomAroundCenter,
  scrollPadDimensions,
} from "./viewportZoom";

describe("viewportZoom", () => {
  it("steps through fixed zoom levels", () => {
    expect(nextZoomLevel(100, 1)).toBe(150);
    expect(nextZoomLevel(300, 1)).toBe(400);
    expect(nextZoomLevel(800, 1)).toBe(1000);
    expect(nextZoomLevel(1000, 1)).toBe(1000);
    expect(nextZoomLevel(100, -1)).toBe(100);
  });

  it("ignores zero-size viewport measurements and retains last valid size", () => {
    const last = { width: 820, height: 460 };
    expect(resolveViewportDimensions({ width: 0, height: 0 }, last)).toEqual(last);
    expect(resolveViewportDimensions({ width: 0, height: 520 }, last)).toEqual(last);
    expect(resolveViewportDimensions({ width: 900, height: 500 }, last)).toEqual({
      width: 900,
      height: 500,
    });
    expect(fitScale(1600, 900, 0, 0)).toBe(0);
  });

  it("fits the image inside the viewport at 100%", () => {
    const fit = fitScale(1600, 900, 800, 450);
    expect(fit).toBe(0.5);
    const at100 = displayCanvasSize(1600, 900, fit, 100);
    expect(at100.width).toBe(800);
    expect(at100.height).toBe(450);
  });

  it("centers the stage inside the scroll pad when the canvas is smaller than the viewport", () => {
    const pad = scrollPadDimensions(800, 400, 900, 500);
    expect(pad.padWidth).toBe(900);
    expect(pad.padHeight).toBe(500);
    expect(pad.offsetX).toBe(50);
    expect(pad.offsetY).toBe(50);
  });

  it("keeps viewport center stable when zooming in", () => {
    const imageW = 1600;
    const imageH = 900;
    const vpW = 800;
    const vpH = 450;
    const fit = fitScale(imageW, imageH, vpW, vpH);
    const at100 = displayCanvasSize(imageW, imageH, fit, 100);
    const padOld = scrollPadDimensions(at100.width, at100.height, vpW, vpH);
    const scrollLeft = padOld.offsetX + at100.width * 0.25;
    const scrollTop = padOld.offsetY + at100.height * 0.25;
    const fx = (scrollLeft + vpW / 2 - padOld.offsetX) / at100.width;
    const scrolled = scrollForZoomAroundCenter(
      vpW,
      vpH,
      scrollLeft,
      scrollTop,
      imageW,
      imageH,
      fit,
      100,
      200,
    );
    const at200 = displayCanvasSize(imageW, imageH, fit, 200);
    const padNew = scrollPadDimensions(at200.width, at200.height, vpW, vpH);
    const centerX = scrolled.scrollLeft + vpW / 2;
    expect((centerX - padNew.offsetX) / at200.width).toBeCloseTo(fx, 2);
  });
});