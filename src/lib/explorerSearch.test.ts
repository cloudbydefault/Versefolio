import { describe, expect, it } from "vitest";
import { explorerSearchKindsForSubview, filterReferenceSearchHits } from "./explorerSearch";
import type { ReferenceSearchHit } from "../types";

describe("explorer search helpers", () => {
  it("filters hits by kind", () => {
    const hits: ReferenceSearchHit[] = [
      { entity_kind: "person", entity_id: "p1", title: "Paul", snippet: "", score: 1 },
      { entity_kind: "place", entity_id: "pl1", title: "Rome", snippet: "", score: 1 },
    ];
    expect(filterReferenceSearchHits(hits, ["person"])).toHaveLength(1);
    expect(filterReferenceSearchHits(hits, ["person"])[0]?.title).toBe("Paul");
  });

  it("maps subviews to kind filters", () => {
    expect(explorerSearchKindsForSubview("people")).toEqual(["person"]);
    expect(explorerSearchKindsForSubview("search")).toBeUndefined();
  });
});