import type { SpaceItemDetail, VerseRef } from "../types";
import { verseKey } from "../types";

export function mergeVerseRefLists(a: VerseRef[], b: VerseRef[]): VerseRef[] {
  const map = new Map<string, VerseRef>();
  for (const r of [...a, ...b]) {
    map.set(verseKey(r), r);
  }
  return [...map.values()].sort((x, y) => {
    if (x.osis_id !== y.osis_id) return x.osis_id.localeCompare(y.osis_id);
    if (x.chapter !== y.chapter) return x.chapter - y.chapter;
    return x.verse - y.verse;
  });
}

function sameChapterBase(refs: VerseRef[]): { edition_id: string; osis_id: string; chapter: number } | null {
  if (refs.length === 0) return null;
  const { edition_id, osis_id, chapter } = refs[0];
  if (refs.every((r) => r.edition_id === edition_id && r.osis_id === osis_id && r.chapter === chapter)) {
    return { edition_id, osis_id, chapter };
  }
  return null;
}

export function refsAdjacentOrOverlapping(existing: VerseRef[], adding: VerseRef[]): boolean {
  const ex = sameChapterBase(existing);
  const ad = sameChapterBase(adding);
  if (!ex || !ad) return false;
  if (ex.edition_id !== ad.edition_id || ex.osis_id !== ad.osis_id || ex.chapter !== ad.chapter) {
    return false;
  }
  const exVerses = existing.map((r) => r.verse);
  const adVerses = adding.map((r) => r.verse);
  const exMin = Math.min(...exVerses);
  const exMax = Math.max(...exVerses);
  const adMin = Math.min(...adVerses);
  const adMax = Math.max(...adVerses);
  if (adMin <= exMax && adMax >= exMin) return true;
  return adMin === exMax + 1 || exMin === adMax + 1;
}

export function findAutoExtendCandidates(
  items: SpaceItemDetail[],
  adding: VerseRef[],
): SpaceItemDetail[] {
  if (adding.length === 0) return [];
  const edition = adding[0].edition_id;
  return items.filter((item) => {
    if (item.item_kind !== "passage" || item.edition_id !== edition) return false;
    const existing = item.verses.map((v) => ({
      edition_id: v.edition_id,
      osis_id: v.osis_id,
      chapter: v.chapter,
      verse: v.verse,
    }));
    if (existing.length === 0) return false;
    const merged = mergeVerseRefLists(existing, adding);
    if (merged.length === existing.length) return false;
    return refsAdjacentOrOverlapping(existing, adding);
  });
}

export function findSameChapterPassageItems(
  items: SpaceItemDetail[],
  adding: VerseRef[],
): SpaceItemDetail[] {
  const base = sameChapterBase(adding);
  if (!base) return [];
  return items.filter((item) => {
    if (item.item_kind !== "passage" || item.edition_id !== base.edition_id) return false;
    const existing = item.verses.map((v) => ({
      edition_id: v.edition_id,
      osis_id: v.osis_id,
      chapter: v.chapter,
      verse: v.verse,
    }));
    return sameChapterBase(existing) !== null;
  });
}

export function passagesMergeCompatible(items: SpaceItemDetail[]): boolean {
  if (items.length < 2) return false;
  const edition = items[0].edition_id;
  if (!items.every((i) => i.item_kind === "passage" && i.edition_id === edition)) return false;
  const refs = items.flatMap((i) =>
    i.verses.map((v) => ({
      edition_id: v.edition_id,
      osis_id: v.osis_id,
      chapter: v.chapter,
      verse: v.verse,
    })),
  );
  return sameChapterBase(refs) !== null;
}