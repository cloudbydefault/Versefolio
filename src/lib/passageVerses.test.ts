import { describe, expect, it } from "vitest";
import type { SpaceItemDetail, VerseRef } from "../types";
import {
  findAutoExtendCandidates,
  mergeVerseRefLists,
  refsAdjacentOrOverlapping,
} from "./passageVerses";

const v = (verse: number): VerseRef => ({
  edition_id: "LSG1910",
  osis_id: "2Kgs",
  chapter: 6,
  verse,
});

function passageItem(verses: number[], id = "si-1"): SpaceItemDetail {
  return {
    id,
    space_id: "sp",
    sort_order: 0,
    edition_id: "LSG1910",
    note: null,
    verses: verses.map((n) => ({
      edition_id: "LSG1910",
      osis_id: "2Kgs",
      book_name: "2 Rois",
      chapter: 6,
      verse: n,
      display_text: "…",
    })),
    tags: [],
    item_kind: "passage",
    lexical_strong: null,
    lexical_lemma: null,
    lexical_language: null,
    lexical_label: null,
    title: null,
    body_markdown: null,
    updated_at: null,
    note_refs: [],
  };
}

describe("passageVerses", () => {
  it("detects adjacent extension 8–15 + 16–17", () => {
    const existing = Array.from({ length: 8 }, (_, i) => v(8 + i));
    const adding = [v(16), v(17)];
    expect(refsAdjacentOrOverlapping(existing, adding)).toBe(true);
    const merged = mergeVerseRefLists(existing, adding);
    expect(merged.map((r) => r.verse)).toEqual([8, 9, 10, 11, 12, 13, 14, 15, 16, 17]);
  });

  it("keeps gaps when merging non-consecutive lists", () => {
    const a = [v(8), v(9), v(10)];
    const b = [v(16), v(17)];
    const merged = mergeVerseRefLists(a, b);
    expect(merged.map((r) => r.verse)).toEqual([8, 9, 10, 16, 17]);
  });

  it("finds auto-extend candidate in Space items", () => {
    const items = [passageItem([8, 9, 10, 11, 12, 13, 14, 15])];
    const adding = [v(16), v(17)];
    expect(findAutoExtendCandidates(items, adding)).toHaveLength(1);
  });
});