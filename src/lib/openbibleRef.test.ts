import { describe, expect, it } from "vitest";
import { parseOpenBibleRef, scriptureRefFromTheographicHref } from "./openbibleRef";

describe("openbibleRef", () => {
  it("parses genesis and theographic hrefs", () => {
    expect(parseOpenBibleRef("Gen.1.1")).toEqual({ osisId: "Gen", chapter: 1, verse: 1 });
    const fromHref = scriptureRefFromTheographicHref("/gen#Gen.37.17");
    expect(fromHref).toEqual({ osisId: "Gen", chapter: 37, verse: 17 });
  });

  it("parses exodus abbreviations in markdown links", () => {
    const r = scriptureRefFromTheographicHref("/exod#Exod.6.20");
    expect(r?.osisId).toBe("Exod");
    expect(r?.chapter).toBe(6);
    expect(r?.verse).toBe(20);
  });
});