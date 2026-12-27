import { describe, expect, it } from "vitest";
import { clusterMapPoints, clusterCellSize } from "./cluster";
import type { ReferencePlaceMapPoint } from "../../types";

const pt = (id: string, sx: number, sy: number): { place: ReferencePlaceMapPoint; sx: number; sy: number } => ({
  sx,
  sy,
  place: {
    id,
    display_name: id,
    latitude: 0,
    longitude: 0,
    source_dataset: "test",
    scripture_ref_count: 0,
    label_priority: 1,
    location_group_key: id,
  },
});

describe("atlas cluster", () => {
  it("merges nearby screen points", () => {
    const items = [pt("a", 10, 10), pt("b", 12, 11)];
    const c = clusterMapPoints(items, 40);
    expect(c).toHaveLength(1);
    expect(c[0]?.kind).toBe("cluster");
  });

  it("dissolves clusters when cell size is zero", () => {
    expect(clusterCellSize(5)).toBe(0);
    const c = clusterMapPoints([pt("a", 0, 0), pt("b", 4, 4)], 0);
    expect(c).toHaveLength(2);
  });
});