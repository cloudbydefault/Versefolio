import { describe, expect, it } from "vitest";
import { formatPassageRef } from "./passageRef";

describe("edit passage selection preview", () => {
  it("formats deselected middle verse with gap", () => {
    const refs = [8, 9, 10, 12, 13, 14, 15, 16, 17].map((verse) => ({
      edition_id: "LSG1910",
      osis_id: "2Kgs",
      chapter: 6,
      verse,
    }));
    expect(formatPassageRef(refs, "2 Rois")).toBe("2 Rois 6:8–10, 12–17");
  });
});