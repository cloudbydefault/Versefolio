/** Theographic duration tokens (e.g. `7D`, `930Y`) → readable phrase; unknown shapes pass through. */
export function formatTimelineDuration(raw: string | null | undefined): string | undefined {
  if (raw == null) return undefined;
  const s = raw.trim();
  if (!s) return undefined;
  const m = /^(\d+)([ymwd])$/i.exec(s);
  if (!m) return s;
  const n = Number.parseInt(m[1]!, 10);
  const unit = m[2]!.toUpperCase();
  const word =
    unit === "Y"
      ? "year"
      : unit === "M"
        ? "month"
        : unit === "W"
          ? "week"
          : unit === "D"
            ? "day"
            : unit;
  return `${n} ${word}${n === 1 ? "" : "s"}`;
}