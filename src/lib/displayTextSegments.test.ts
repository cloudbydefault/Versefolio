import { describe, expect, it } from "vitest";
import {
  displayTextFromSegments,
  plainTextFromStrongsSegments,
  segmentDisplayText,
  wordsMatch,
} from "./displayTextSegments";
import type { TranslationWordAnnotation } from "../types";

describe("segmentDisplayText", () => {
  it("reconstructs canonical display text losslessly", () => {
    const samples = [
      "Au commencement, Dieu créa les cieux et la terre.",
      "Car Dieu a tant aimé le monde qu’il a donné son Fils unique,",
    ];
    for (const t of samples) {
      expect(displayTextFromSegments(segmentDisplayText(t))).toBe(t);
    }
  });

  it("strongs plain text invariant matches display_text", () => {
    const display = "Au commencement, Dieu créa les cieux et la terre.";
    const segments = segmentDisplayText(display);
    const anns = new Map<number, TranslationWordAnnotation>([
      [
        1,
        {
          annotation_key: "x",
          edition_id: "LSG1910",
          osis_id: "Gen",
          chapter: 1,
          verse_label: "1",
          word_index: 1,
          surface: "commencement",
          strong_ids: "H7225",
          source_ref: "",
        },
      ],
    ]);
    expect(plainTextFromStrongsSegments(segments, anns)).toBe(display);
  });

  it("rejects USFM leakage in annotation surfaces", () => {
    expect(wordsMatch("Dieu", "*, Dieu \\w créa")).toBe(false);
    expect(wordsMatch("créa", "créa")).toBe(true);
  });
});