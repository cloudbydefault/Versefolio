import { describe, expect, it } from "vitest";
import { dropTargetValid } from "./dndSession";
import { isDescendantSpace } from "./spacesTree";
import type { SpaceSummary } from "../types";

describe("dropTargetValid", () => {
  const spaces: SpaceSummary[] = [
    { id: "root", name: "R", note: null, item_count: 0, updated_at: "" },
    { id: "child", name: "C", note: null, parent_id: "root", item_count: 0, updated_at: "" },
  ];

  it("rejects space onto descendant", () => {
    expect(
      dropTargetValid(
        { kind: "space", spaceId: "root" },
        { type: "space", spaceId: "child" },
        {
          activeSpaceId: null,
          isDescendantSpace: (a, b) => isDescendantSpace(spaces, a, b),
        },
      ),
    ).toBe(false);
  });

  it("allows verses onto any space", () => {
    expect(
      dropTargetValid(
        { kind: "verses", refs: [] },
        { type: "space", spaceId: "x" },
        {
          activeSpaceId: null,
          isDescendantSpace: (a, b) => isDescendantSpace(spaces, a, b),
        },
      ),
    ).toBe(true);
  });
});