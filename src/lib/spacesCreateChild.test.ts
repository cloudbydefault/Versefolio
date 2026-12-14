import { describe, expect, it } from "vitest";
import { spacesCreateChildPayload } from "./spacesCreateChild";

describe("spacesCreateChildPayload", () => {
  it("builds IPC arguments for a named child Space", () => {
    expect(
      spacesCreateChildPayload("parent-uuid", "Dothan", "  Elijah's hiding place  "),
    ).toEqual({
      parentId: "parent-uuid",
      name: "Dothan",
      description: "Elijah's hiding place",
    });
  });

  it("omits empty description", () => {
    expect(spacesCreateChildPayload("p", "Elisha", "   ")).toEqual({
      parentId: "p",
      name: "Elisha",
      description: null,
    });
  });

  it("rejects blank names", () => {
    expect(() => spacesCreateChildPayload("p", "  ")).toThrow(/required/i);
  });
});