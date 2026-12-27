import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { latLonToPercent, pointInBounds } from "./projection";
import type { StaticAtlasManifest } from "./types";
import { pickViewForPlace } from "./pickView";

function loadManifest(): StaticAtlasManifest {
  const p = resolve(process.cwd(), "public/map/atlas/static/manifest.json");
  return JSON.parse(readFileSync(p, "utf8")) as StaticAtlasManifest;
}

describe("static atlas manifest", () => {
  const manifest = loadManifest();

  it("includes six regional map views with images", () => {
    expect(manifest.views).toHaveLength(6);
    const ids = new Set(manifest.views.map((v) => v.id));
    expect(ids).toEqual(
      new Set(["world", "israel", "galilee", "egypt", "mesopotamia", "anatolia"]),
    );
    for (const v of manifest.views) {
      expect(v.image).toMatch(/^\/map\/atlas\/static\/\w+\.png$/);
      expect(v.width).toBeGreaterThan(400);
      expect(v.height).toBeGreaterThan(200);
    }
  });

  it("places Jerusalem and Babylon inside expected views", () => {
    const stub = (name: string, lat: number, lon: number) => ({
      id: name,
      display_name: name,
      latitude: lat,
      longitude: lon,
      label_priority: 100,
      source_dataset: "test",
      scripture_ref_count: 1,
      location_group_key: name,
    });
    const jerusalem = stub("Jerusalem", 31.7683, 35.2137);
    const babylon = stub("Babylon", 32.54, 44.42);
    expect(pickViewForPlace(jerusalem, manifest.views).id).toBe("israel");
    expect(pickViewForPlace(babylon, manifest.views).id).toBe("mesopotamia");
    const israel = manifest.views.find((v) => v.id === "israel")!;
    const pct = latLonToPercent(jerusalem.latitude, jerusalem.longitude, israel.bounds);
    expect(pct.leftPct).toBeGreaterThan(5);
    expect(pct.leftPct).toBeLessThan(95);
    expect(pct.topPct).toBeGreaterThan(5);
    expect(pct.topPct).toBeLessThan(95);
    expect(pointInBounds(jerusalem.latitude, jerusalem.longitude, israel.bounds)).toBe(true);
  });
});