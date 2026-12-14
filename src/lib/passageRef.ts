import type { SpaceItemDetail, VerseRef } from "../types";
import { mergeVerseRefLists } from "./passageVerses";

/** Human-readable passage reference with gaps (e.g. 2 Kgs 6:8–10, 16–17). */
export function formatPassageRef(refs: VerseRef[], bookName?: string): string {
  if (refs.length === 0) return "";
  const name = bookName ?? refs[0].osis_id;
  const groups = new Map<string, number[]>();
  for (const r of refs) {
    const k = `${r.osis_id}\0${r.chapter}`;
    const list = groups.get(k) ?? [];
    list.push(r.verse);
    groups.set(k, list);
  }
  const parts: string[] = [];
  for (const [key, verses] of groups.entries()) {
    const [osis, ch] = key.split("\0");
    const label = osis === refs[0].osis_id && bookName ? name : osis;
    verses.sort((a, b) => a - b);
    const segs: string[] = [];
    let start = verses[0];
    let prev = verses[0];
    for (let i = 1; i <= verses.length; i++) {
      const v = verses[i];
      if (v === prev + 1) {
        prev = v;
        continue;
      }
      segs.push(start === prev ? `${start}` : `${start}–${prev}`);
      if (i < verses.length) {
        start = verses[i]!;
        prev = verses[i]!;
      }
    }
    parts.push(`${label} ${ch}:${segs.join(", ")}`);
  }
  return parts.join("; ");
}

export function refsFromPassageItem(item: SpaceItemDetail): VerseRef[] {
  return item.verses.map((v) => ({
    edition_id: v.edition_id,
    osis_id: v.osis_id,
    chapter: v.chapter,
    verse: v.verse,
  }));
}

export function passageItemLabel(item: SpaceItemDetail): string {
  const refs = refsFromPassageItem(item);
  const book = item.verses[0]?.book_name;
  return formatPassageRef(refs, book);
}

export function previewMergedRef(items: SpaceItemDetail[]): string {
  const refs = items
    .flatMap((i) => refsFromPassageItem(i))
    .reduce((acc, r) => mergeVerseRefLists(acc, [r]), [] as VerseRef[]);
  const book = items[0]?.verses[0]?.book_name;
  return formatPassageRef(refs, book);
}