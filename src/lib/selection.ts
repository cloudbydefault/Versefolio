import type { VerseDetail, VerseRef } from "../types";
import { parseVerseKey, verseKey } from "../types";
import { formatPassageRef } from "./passageRef";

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
    .sort((a, b) => {
      if (a.osis_id !== b.osis_id) return a.osis_id.localeCompare(b.osis_id);
      if (a.chapter !== b.chapter) return a.chapter - b.chapter;
      return a.verse - b.verse;
    });
  return refs;
}

export function formatRefList(refs: VerseRef[], bookName?: string): string {
  if (refs.length === 0) return "";
  const sameChapter = refs.every(
    (r) => r.osis_id === refs[0].osis_id && r.chapter === refs[0].chapter,
  );
  if (!sameChapter) return `${refs.length} verses selected`;
  return formatPassageRef(refs, bookName);
}