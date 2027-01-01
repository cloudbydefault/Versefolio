import type { PrayerJournalEntry } from "../types";

export const PRAYER_CARD_COLORS = [
  "#7c8db5",
  "#5b9aa9",
  "#6b9e78",
  "#c4a03d",
  "#c97b5a",
  "#b56b7a",
  "#9b7ec8",
  "#6b7280",
] as const;

export function normalizePrayerThemeName(name: string): string {
  return name.trim();
}

export function isBuiltinPrayerTheme(name: string): boolean {
  const n = normalizePrayerThemeName(name);
  if (!n) return false;
  return PRAYER_THEME_SUGGESTIONS.some((b) => b.toLowerCase() === n.toLowerCase());
}

export function themeNameConflict(
  name: string,
  customThemes: { name: string }[],
  exceptName?: string,
): string | null {
  const n = normalizePrayerThemeName(name);
  if (!n) return "Theme name cannot be empty";
  if (isBuiltinPrayerTheme(n)) return `"${n}" is a built-in theme`;
  const lower = n.toLowerCase();
  const exceptLower = exceptName?.toLowerCase();
  if (
    customThemes.some(
      (t) => t.name.toLowerCase() === lower && t.name.toLowerCase() !== exceptLower,
    )
  ) {
    return `A theme named "${n}" already exists`;
  }
  return null;
}

/** Group journal scripture refs by edition + passage for display/editing. */
export function groupJournalScriptureRefs(refs: import("../types").VerseRef[]) {
  const groups: {
    key: string;
    edition_id: string;
    osis_id: string;
    chapter: number;
    refs: import("../types").VerseRef[];
  }[] = [];
  const map = new Map<string, (typeof groups)[0]>();
  for (const r of refs) {
    const key = `${r.edition_id}\0${r.osis_id}\0${r.chapter}`;
    let g = map.get(key);
    if (!g) {
      g = { key, edition_id: r.edition_id, osis_id: r.osis_id, chapter: r.chapter, refs: [] };
      map.set(key, g);
      groups.push(g);
    }
    g.refs.push(r);
  }
  for (const g of groups) {
    g.refs.sort((a, b) => a.verse - b.verse);
  }
  return groups;
}

export const PRAYER_THEME_SUGGESTIONS = [
  "Family",
  "Spiritual growth",
  "Thanksgiving",
  "Health",
  "Mission",
  "Work",
  "Community",
  "Wisdom",
] as const;

export function sortJournalEntriesDesc(entries: PrayerJournalEntry[]): PrayerJournalEntry[] {
  return [...entries].sort((a, b) => {
    const byDate = b.entry_date.localeCompare(a.entry_date);
    if (byDate !== 0) return byDate;
    return b.created_at.localeCompare(a.created_at);
  });
}

/** ISO date (YYYY-MM-DD) from prayer item created_at */
export function prayerRequestDate(item: { created_at: string }): string {
  return item.created_at.slice(0, 10);
}