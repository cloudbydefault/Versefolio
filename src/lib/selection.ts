import type { VerseDetail, VerseRef } from "../types";
import { parseVerseKey, verseKey } from "../types";

export function toggleInSet(set: Set<string>, key: string): Set<string> {
  const next = new Set(set);
  if (next.has(key)) next.delete(key);
  else next.add(key);
  return next;
}

export function selectRange(
  verses: VerseDetail[],
  anchorKey: string,
  targetKey: string,
  editionId: string,
): Set<string> {
  const keys = verses.map((v) =>
    verseKey({ edition_id: editionId, osis_id: v.osis_id, chapter: v.chapter, verse: v.verse }),
  );
  const a = keys.indexOf(anchorKey);
  const b = keys.indexOf(targetKey);
  if (a < 0 || b < 0) return new Set([targetKey]);
  const [start, end] = a < b ? [a, b] : [b, a];
  return new Set(keys.slice(start, end + 1));
}

export function refsFromSelection(selection: Set<string>): VerseRef[] {
  const refs = [...selection]
    .map(parseVerseKey)
    .filter((r): r is VerseRef => r !== null)
    .sort((a, b) => a.verse - b.verse);
  return refs;
}

export function formatRefList(refs: VerseRef[], bookName?: string): string {
  if (refs.length === 0) return "";
  const name = bookName ?? refs[0].osis_id;
  const sameChapter = refs.every(
    (r) => r.osis_id === refs[0].osis_id && r.chapter === refs[0].chapter,
  );
  if (!sameChapter) return `${refs.length} verses selected`;
  const verses = refs.map((r) => r.verse);
  const range =
    verses.length === 1
      ? `${verses[0]}`
      : `${verses[0]}–${verses[verses.length - 1]}`;
  return `${name} ${refs[0].chapter}:${range}`;
}