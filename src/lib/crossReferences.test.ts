import { describe, expect, it } from "vitest";
import { mergeCrossReferencePages, sortCrossReferenceHits } from "./crossReferences";
import type { CrossReferenceHit } from "../types";

const hit = (partial: Partial<CrossReferenceHit> & Pick<CrossReferenceHit, "osis_id">): CrossReferenceHit => ({
  to_ref: partial.to_ref ?? "ref",
  votes: partial.votes ?? 1,
  osis_id: partial.osis_id,
  chapter: partial.chapter ?? 1,
  verse: partial.verse ?? 1,
  verse_end: partial.verse_end ?? partial.verse ?? 1,
  direction: partial.direction ?? "outgoing",
  display_text: partial.display_text,
});

describe("cross reference helpers", () => {
  it("sorts by votes descending", () => {
    const sorted = sortCrossReferenceHits(
      [hit({ osis_id: "John", votes: 2 }), hit({ osis_id: "Matt", votes: 9 })],
      "votes",
    );
    expect(sorted[0]?.osis_id).toBe("Matt");
  });

  it("merges lists and de-duplicates identical direction rows", () => {
    const merged = mergeCrossReferencePages(
      [
        hit({ osis_id: "John", chapter: 3, verse: 16, direction: "outgoing" }),
        hit({ osis_id: "John", chapter: 3, verse: 16, direction: "outgoing" }),
      ],
      [hit({ osis_id: "John", chapter: 3, verse: 16, direction: "incoming" })],
    );
    expect(merged).toHaveLength(2);
  });
});