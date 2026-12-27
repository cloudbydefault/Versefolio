import { describe, expect, it } from "vitest";
import { clusterPlacesByScreenProximity } from "./screenClusterPlaces";

const bounds = { west: 35, east: 36, south: 31.5, north: 33 };

describe("screenClusterPlaces", () => {
  it("merges places that project to nearby pixels", () => {
    const stub = (id: string, lat: number, lon: number) => ({
      id,
      display_name: id,
      latitude: lat,
      longitude: lon,
      label_priority: 50,
      source_dataset: "t",
      scripture_ref_count: 1,
      location_group_key: id,
    });
    const a = stub("a", 31.78, 35.21);
    const b = stub("b", 31.7801, 35.2101);
    const stacks = clusterPlacesByScreenProximity([a, b], bounds, 800, 800, 40);
    expect(stacks).toHaveLength(1);
    expect(stacks[0]!.places).toHaveLength(2);
    expect(stacks[0]!.latitude).toBe(a.latitude);
  });
});