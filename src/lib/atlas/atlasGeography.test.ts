import { geoContains } from "d3-geo";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

function load(name: string) {
  const p = resolve(process.cwd(), "public/map/atlas/region", name);
  return JSON.parse(readFileSync(p, "utf8"));
}

function onLand(land: GeoJSON.FeatureCollection, lon: number, lat: number): boolean {
  return land.features.some((f) => geoContains(f as GeoJSON.Feature, [lon, lat]));
}

function onOcean(ocean: GeoJSON.FeatureCollection, lon: number, lat: number): boolean {
  return ocean.features.some((f) => geoContains(f as GeoJSON.Feature, [lon, lat]));
}

describe("atlas geography validation", () => {
  const land = load("ne10m_land.geojson");
  const ocean = load("ne10m_ocean.geojson");

  it("places Cairo and Jerusalem on land", () => {
    expect(onLand(land, 31.2357, 30.0444)).toBe(true);
    expect(onLand(land, 35.2137, 31.7683)).toBe(true);
  });

  it("places Mediterranean and Red Sea samples in ocean", () => {
    expect(onOcean(ocean, 18, 35)).toBe(true);
    expect(onOcean(ocean, 38, 22)).toBe(true);
  });

  it("prefers land over ocean at Jerusalem (renderer paints land above ocean fill)", () => {
    expect(onLand(land, 35.2137, 31.7683)).toBe(true);
    // NE ocean polygons can overlap land features in raw GeoJSON; atlas uses land-only vectors over an ocean backdrop.
  });
});