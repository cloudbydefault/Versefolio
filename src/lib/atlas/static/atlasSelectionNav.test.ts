import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import type { ReferencePlaceMapPoint } from "../../../types";
import { pickViewForSelection, pickViewForSinglePlace } from "./atlasSelectionNav";
import type { StaticAtlasManifest } from "./types";

function loadViews() {
  const p = resolve(process.cwd(), "public/map/atlas/static/manifest.json");
  return (JSON.parse(readFileSync(p, "utf8")) as StaticAtlasManifest).views;
}

const stub = (name: string, lat: number, lon: number): ReferencePlaceMapPoint => ({
  id: name,
  display_name: name,
  latitude: lat,
  longitude: lon,
  source_dataset: "test",
  scripture_ref_count: 1,
  label_priority: 1,
  location_group_key: `${lat},${lon}`,
});

describe("atlasSelectionNav", () => {
  const views = loadViews();

  it("sends Jerusalem to the jerusalem_judea study map", () => {
    const jerusalem = stub("Jerusalem", 31.7683, 35.2137);
    expect(pickViewForSinglePlace(jerusalem, views).id).toBe("jerusalem_judea");
  });

  it("fits Jerusalem and Jericho on jordan_valley or regional view", () => {
    const jerusalem = stub("Jerusalem", 31.7683, 35.2137);
    const jericho = stub("Jericho", 31.874, 35.444);
    const { view } = pickViewForSelection([jerusalem, jericho], views);
    expect(["jordan_valley", "israel", "galilee", "jerusalem_judea"].includes(view.id)).toBe(true);
  });

  it("uses a Galilee regional map for Capernaum, Bethsaida and Nazareth", () => {
    const cap = stub("Capernaum", 32.88, 35.575);
    const beth = stub("Bethsaida", 32.91, 35.63);
    const naz = stub("Nazareth", 32.7, 35.29);
    const { view, outside } = pickViewForSelection([cap, beth, naz], views);
    expect(["galilee_sea", "galilee"].includes(view.id)).toBe(true);
    expect(outside).toHaveLength(0);
  });

  it("falls back to Biblical World for Rome, Corinth and Ephesus", () => {
    const rome = stub("Rome", 41.8922, 12.4852);
    const corinth = stub("Corinth", 37.905, 22.928);
    const ephesus = stub("Ephesus", 37.939, 27.341);
    const { view, outside } = pickViewForSelection([rome, corinth, ephesus], views);
    expect(view.id).toBe("world");
    expect(outside).toHaveLength(0);
  });
});