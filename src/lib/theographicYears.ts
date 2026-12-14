/**
 * Theographic stores years as signed integers: negative = BCE, positive = CE.
 * See Theographic `People.csv` birth/death columns (imported without rescaling).
 */
export const THEOGRAPHIC_CHRONOLOGY_LABEL =
  "Years from Theographic (negative = BCE, positive = CE).";

export function formatTheographicYear(year: number | null | undefined): string {
  if (year == null) return "Unknown";
  if (year < 0) return `${Math.abs(year)} BCE`;
  if (year === 0) return "0 CE";
  return `${year} CE`;
}

export function formatTheographicYearRange(
  birth: number | null | undefined,
  death: number | null | undefined,
): string | undefined {
  if (birth == null && death == null) return undefined;
  const a = formatTheographicYear(birth);
  const b = formatTheographicYear(death);
  if (birth == null) return `Unknown – ${b}`;
  if (death == null) return `${a} – Unknown`;
  return `${a} – ${b}`;
}