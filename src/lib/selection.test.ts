import { describe, expect, it } from "vitest";
import { formatRefList, refsFromSelection, selectRange, toggleInSet } from "./selection";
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

  it("toggleInSet adds and removes without modifiers", () => {
    const k16 = verseKey({ edition_id: "BSB", osis_id: "John", chapter: 3, verse: 16 });
    const k17 = verseKey({ edition_id: "BSB", osis_id: "John", chapter: 3, verse: 17 });
    const a = toggleInSet(new Set(), k16);
    expect(a.has(k16)).toBe(true);
    const b = toggleInSet(a, k17);
    expect(b.size).toBe(2);
    const c = toggleInSet(b, k16);
    expect(c.has(k16)).toBe(false);
    expect(c.has(k17)).toBe(true);
  });

  it("formats reference label", () => {
    const k16 = verseKey(chapter[0]);
    const k17 = verseKey(chapter[1]);
    const refs = refsFromSelection(selectRange(chapter, k16, k17, "BSB"));
    expect(formatRefList(refs, "John")).toBe("John 3:16–17");
  });
});