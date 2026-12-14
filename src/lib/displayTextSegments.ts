import type { TranslationWordAnnotation } from "../types";

export type DisplaySegment =
  | { kind: "word"; text: string; wordIndex: number }
  | { kind: "text"; text: string };

const WORD_CHAR = /[\p{L}\p{N}'’_\u00df]/u;

export function isWordChar(c: string): boolean {
  return WORD_CHAR.test(c);
}

/** Split display text into words and literal punctuation/whitespace runs (lossless join). */
export function segmentDisplayText(text: string): DisplaySegment[] {
  const out: DisplaySegment[] = [];
  let i = 0;
  let wordIndex = 0;
  while (i < text.length) {
    const cp = text.codePointAt(i)!;
    const ch = String.fromCodePoint(cp);
    if (isWordChar(ch)) {
      const start = i;
      i += ch.length;
      while (i < text.length) {
        const c2 = String.fromCodePoint(text.codePointAt(i)!);
        if (!isWordChar(c2)) break;
        i += c2.length;
      }
      out.push({ kind: "word", text: text.slice(start, i), wordIndex });
      wordIndex += 1;
    } else {
      const start = i;
      i += ch.length;
      while (i < text.length) {
        const c2 = String.fromCodePoint(text.codePointAt(i)!);
        if (isWordChar(c2)) break;
        i += c2.length;
      }
      out.push({ kind: "text", text: text.slice(start, i) });
    }
  }
  return out;
}

export function displayTextFromSegments(segments: DisplaySegment[]): string {
  return segments.map((s) => s.text).join("");
}

function normalizeWord(s: string): string {
  return s
    .trim()
    .replace(/^[^\p{L}\p{N}'’]+|[^\p{L}\p{N}'’]+$/gu, "")
    .toLowerCase();
}

export function wordsMatch(displayWord: string, annotationSurface: string): boolean {
  if (/[\\|]/.test(annotationSurface)) return false;
  const a = normalizeWord(displayWord);
  const b = normalizeWord(annotationSurface);
  if (!a || !b) return false;
  return a === b || a.includes(b) || b.includes(a);
}

export function plainTextFromStrongsSegments(
  segments: DisplaySegment[],
  annotationsByWordIndex: Map<number, TranslationWordAnnotation>,
): string {
  return segments
    .map((seg) => {
      if (seg.kind === "text") return seg.text;
      const ann = annotationsByWordIndex.get(seg.wordIndex);
      if (ann && wordsMatch(seg.text, ann.surface)) return seg.text;
      return seg.text;
    })
    .join("");
}