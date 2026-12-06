import { describe, expect, it } from "vitest";
import { formatRefList, refsFromSelection, selectRange } from "./selection";
import type { VerseDetail } from "../types";
import { verseKey } from "../types";

const chapter: VerseDetail[] = [
  {
    edition_id: "BSB",
    osis_id: "John",
    book_name: "John",
    chapter: 3,
    verse: 16,
    display_text: "…",
  },
  {
    edition_id: "BSB",
    osis_id: "John",
    book_name: "John",
    chapter: 3,
    verse: 17,
    display_text: "…",
  },
];

describe("selection helpers", () => {
  it("builds contiguous range", () => {
    const k16 = verseKey({ edition_id: "BSB", osis_id: "John", chapter: 3, verse: 16 });
    const k17 = verseKey({ edition_id: "BSB", osis_id: "John", chapter: 3, verse: 17 });
    const set = selectRange(chapter, k16, k17, "BSB");
    expect(set.size).toBe(2);
    expect(refsFromSelection(set).map((r) => r.verse)).toEqual([16, 17]);
  });

  it("formats reference label", () => {
    const k16 = verseKey(chapter[0]);
    const k17 = verseKey(chapter[1]);
    const refs = refsFromSelection(selectRange(chapter, k16, k17, "BSB"));
    expect(formatRefList(refs, "John")).toBe("John 3:16–17");
  });
});