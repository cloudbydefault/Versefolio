import { describe, expect, it } from "vitest";
import type { PrayerJournalEntry } from "../types";
import {
  groupJournalScriptureRefs,
  isBuiltinPrayerTheme,
  prayerRequestDate,
  sortJournalEntriesDesc,
  themeNameConflict,
} from "./prayerJournalUi";

function journalEntry(partial: Partial<PrayerJournalEntry> & Pick<PrayerJournalEntry, "id" | "entry_date">): PrayerJournalEntry {
  return {
    card_id: "card-1",
    entry_kind: "note",
    body: "text",
    country: null,
    city: null,
    scripture_refs: [],
    created_at: "2026-01-01T12:00:00Z",
    updated_at: "2026-01-01T12:00:00Z",
    ...partial,
  };
}

describe("sortJournalEntriesDesc", () => {
  it("orders by entry_date descending", () => {
    const entries = [
      journalEntry({ id: "a", entry_date: "2026-01-01", created_at: "2026-01-01T10:00:00Z" }),
      journalEntry({ id: "b", entry_date: "2026-06-15", created_at: "2026-06-15T10:00:00Z" }),
      journalEntry({ id: "c", entry_date: "2026-03-10", created_at: "2026-03-10T10:00:00Z" }),
    ];
    expect(sortJournalEntriesDesc(entries).map((e) => e.id)).toEqual(["b", "c", "a"]);
  });

  it("uses created_at when entry_date matches", () => {
    const entries = [
      journalEntry({ id: "older", entry_date: "2026-01-01", created_at: "2026-01-01T08:00:00Z" }),
      journalEntry({ id: "newer", entry_date: "2026-01-01", created_at: "2026-01-01T18:00:00Z" }),
    ];
    expect(sortJournalEntriesDesc(entries).map((e) => e.id)).toEqual(["newer", "older"]);
  });

  it("reorders when entry date is edited to an earlier day", () => {
    const before = journalEntry({
      id: "moved",
      entry_date: "2026-12-01",
      created_at: "2026-12-01T12:00:00Z",
    });
    const after = journalEntry({
      ...before,
      entry_date: "2026-01-05",
    });
    const list = sortJournalEntriesDesc([
      journalEntry({ id: "keep", entry_date: "2026-06-01", created_at: "2026-06-01T12:00:00Z" }),
      before,
    ]);
    const updated = list.map((e) => (e.id === "moved" ? after : e));
    expect(sortJournalEntriesDesc(updated).map((e) => e.id)).toEqual(["keep", "moved"]);
  });
});

describe("prayerRequestDate", () => {
  it("returns YYYY-MM-DD from created_at", () => {
    expect(prayerRequestDate({ created_at: "2025-11-20T09:30:00Z" })).toBe("2025-11-20");
  });
});

describe("prayer theme names", () => {
  it("detects built-in themes case-insensitively", () => {
    expect(isBuiltinPrayerTheme("family")).toBe(true);
    expect(isBuiltinPrayerTheme("My theme")).toBe(false);
  });

  it("rejects duplicate custom theme names", () => {
    expect(themeNameConflict("Neighbors", [{ name: "Neighbors" }])).toMatch(/already exists/);
    expect(themeNameConflict("neighbors", [{ name: "Neighbors" }], "Neighbors")).toBeNull();
  });
});

describe("groupJournalScriptureRefs", () => {
  it("groups verses by edition and chapter", () => {
    const groups = groupJournalScriptureRefs([
      { edition_id: "BSB", osis_id: "John", chapter: 3, verse: 16 },
      { edition_id: "BSB", osis_id: "John", chapter: 3, verse: 17 },
    ]);
    expect(groups).toHaveLength(1);
    expect(groups[0]!.refs).toHaveLength(2);
  });
});