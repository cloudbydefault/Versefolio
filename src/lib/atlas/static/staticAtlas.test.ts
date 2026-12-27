import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { latLonToPercent, pointInBounds } from "./projection";
import { pickViewForPlace } from "./pickView";
import type { StaticAtlasManifest } from "./types";

function loadManifest(): StaticAtlasManifest {
  const p = resolve(process.cwd(), "public/map/atlas/static/manifest.json");
  return JSON.parse(readFileSync(p, "utf8")) as StaticAtlasManifest;
}

describe("static atlas manifest", () => {
  const manifest = loadManifest();

  it("includes overview and study map views with images", () => {
    expect(manifest.views.length).toBeGreaterThanOrEqual(10);
    const ids = new Set(manifest.views.map((v) => v.id));
    for (const id of [
      "world",
      "israel",
      "galilee",
      "egypt",
      "mesopotamia",
      "anatolia",
      "jerusalem_judea",
      "galilee_sea",
      "samaria_central",
      "jordan_valley",
    ]) {
      expect(ids.has(id)).toBe(true);
    }
    for (const v of manifest.views) {
      expect(v.image).toMatch(/^\/map\/atlas\/static\/\w+\.png$/);
      expect(v.width).toBeGreaterThan(400);
      expect(v.height).toBeGreaterThan(200);
    }
    const study = manifest.views.filter((v) => v.tier === "study");
    expect(study).toHaveLength(4);
  });

  it("places Jerusalem on the jerusalem_judea study map", () => {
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
    expect(pickViewForPlace(jerusalem, manifest.views).id).toBe("jerusalem_judea");
    const israel = manifest.views.find((v) => v.id === "jerusalem_judea")!;
    const pct = latLonToPercent(jerusalem.latitude, jerusalem.longitude, israel.bounds);
    expect(pct.leftPct).toBeGreaterThan(5);
    expect(pct.leftPct).toBeLessThan(95);
    expect(pointInBounds(jerusalem.latitude, jerusalem.longitude, israel.bounds)).toBe(true);
  });
});