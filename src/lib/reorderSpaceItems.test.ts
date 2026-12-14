import { describe, expect, it } from "vitest";
import { moveItemByDelta, reorderItemIds } from "./reorderSpaceItems";

describe("reorderItemIds", () => {
  it("moves a block before a target id", () => {
    expect(reorderItemIds(["a", "b", "c", "d"], ["c"], "a")).toEqual(["c", "a", "b", "d"]);
  });

  it("appends when insertBefore is null", () => {
    expect(reorderItemIds(["a", "b"], ["a"], null)).toEqual(["b", "a"]);
  });

  it("preserves relative order for multi drag", () => {
    expect(reorderItemIds(["a", "b", "c", "d", "e"], ["b", "d"], "a")).toEqual(["b", "d", "a", "c", "e"]);
  });
});

describe("moveItemByDelta", () => {
  it("shifts a single item down", () => {
    expect(moveItemByDelta(["a", "b", "c"], ["b"], 1)).toEqual(["a", "c", "b"]);
  });
});