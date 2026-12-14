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
});