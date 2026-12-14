import type { CrossReferenceHit } from "../types";

export type CrossRefSort = "votes" | "canonical";

/** Stable sort for cross-reference rows (testable without Tauri). */
export function sortCrossReferenceHits(hits: CrossReferenceHit[], sort: CrossRefSort): CrossReferenceHit[] {
  const copy = [...hits];
  if (sort === "canonical") {
    copy.sort((a, b) => {
      const book = a.osis_id.localeCompare(b.osis_id);
      if (book !== 0) return book;
      if (a.chapter !== b.chapter) return a.chapter - b.chapter;
      return a.verse - b.verse;
    });
    return copy;
  }
  copy.sort((a, b) => b.votes - a.votes);
  return copy;
}

export function mergeCrossReferencePages(
  outgoing: CrossReferenceHit[],
  incoming: CrossReferenceHit[],
): CrossReferenceHit[] {
  const seen = new Set<string>();
  const out: CrossReferenceHit[] = [];
  for (const h of [...outgoing, ...incoming]) {
    const key = `${h.direction}:${h.osis_id}:${h.chapter}:${h.verse}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(h);
  }
  return out;
}