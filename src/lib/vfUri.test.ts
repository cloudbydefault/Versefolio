import { describe, expect, it } from "vitest";
import { parseVfUri } from "./vfUri";

describe("vf: uri parser", () => {
  it("parses person and place links", () => {
    expect(parseVfUri("vf:person/abc")).toEqual({ kind: "person", entityId: "abc" });
    expect(parseVfUri("vf:place/jerusalem")).toEqual({ kind: "place", entityId: "jerusalem" });
  });

  it("parses scripture links", () => {
    expect(parseVfUri("vf:scripture/BSB/John/3/16")).toEqual({
      kind: "scripture",
      editionId: "BSB",
      osisId: "John",
      chapter: 3,
      verse: 16,
    });
  });
});