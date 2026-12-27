/**
 * Theographic ISO astronomical years (Jones traditional chronology for events/people).
 * @see https://github.com/robertrouse/theographic-bible-metadata/blob/master/docs/chronology-and-dates.md
 */
export const CHRONOLOGY_JONES_LABEL =
  "Traditional chronology (Floyd Nolen Jones / Theographic events & people).";
export const CHRONOLOGY_SCRIPTURE_LABEL =
  "Scripture narrative order (canonical sequence; absolute dates not imposed where uncertain).";
export const CHRONOLOGY_VERSE_YEAR_LABEL =
  "Verse years (Torrey/TSK / Ussher-derived yearNum — not the Jones event timeline).";

/** ISO astronomical year → readable BCE/CE (no historical year 0). */
export function formatAstronomicalYear(year: number | null | undefined): string {
  if (year == null || Number.isNaN(year)) return "Unknown";
  if (year <= 0) return `${1 - year} BCE`;
  return `${year} CE`;
}

export function formatAstronomicalYearRange(
  start: number | null | undefined,
  end: number | null | undefined,
): string | undefined {
  if (start == null && end == null) return undefined;
  const a = formatAstronomicalYear(start);
  const b = formatAstronomicalYear(end);
  if (start == null) return `Unknown – ${b}`;
  if (end == null || end === start) return a;
  return `${a} – ${b}`;
}

/** @deprecated Use formatAstronomicalYear — kept for gradual migration */
export const formatTheographicYear = formatAstronomicalYear;
export const formatTheographicYearRange = formatAstronomicalYearRange;
export const THEOGRAPHIC_CHRONOLOGY_LABEL = CHRONOLOGY_JONES_LABEL;