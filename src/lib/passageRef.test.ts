import { describe, expect, it } from "vitest";
import { formatPassageRef } from "./passageRef";

describe("formatPassageRef", () => {
  it("shows gaps for non-consecutive verses", () => {
    const refs = [
      { edition_id: "LSG", osis_id: "2Kgs", chapter: 6, verse: 8 },
      { edition_id: "LSG", osis_id: "2Kgs", chapter: 6, verse: 9 },
      { edition_id: "LSG", osis_id: "2Kgs", chapter: 6, verse: 10 },
      { edition_id: "LSG", osis_id: "2Kgs", chapter: 6, verse: 16 },
      { edition_id: "LSG", osis_id: "2Kgs", chapter: 6, verse: 17 },
    ];
    expect(formatPassageRef(refs, "2 Rois")).toBe("2 Rois 6:8–10, 16–17");
  });

  it("collapses consecutive chapter ranges", () => {
    const heb = Array.from({ length: 6 }, (_, i) => ({
      edition_id: "BSB",
      osis_id: "Heb",
      chapter: 11,
      verse: i + 1,
    }));
    expect(formatPassageRef(heb, "Hebrews")).toBe("Hebrews 11:1–6");
    const rom = Array.from({ length: 9 }, (_, i) => ({
      edition_id: "BSB",
      osis_id: "Rom",
      chapter: 8,
      verse: 31 + i,
    }));
    expect(formatPassageRef(rom, "Romans")).toBe("Romans 8:31–39");
  });
});