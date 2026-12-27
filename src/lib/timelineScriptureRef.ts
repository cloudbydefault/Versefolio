import type { ReferenceScriptureRef } from "../types";

export function formatTimelineScriptureRef(ref: ReferenceScriptureRef): string {
  const base = `${ref.osis_id} ${ref.chapter}:${ref.verse}`;
  if (ref.verse_end != null && ref.verse_end > ref.verse) {
    return `${ref.osis_id} ${ref.chapter}:${ref.verse}–${ref.verse_end}`;
  }
  return base;
}

export function formatTimelineScriptureRefs(refs: ReferenceScriptureRef[], max = 2): string {
  if (refs.length === 0) return "—";
  const shown = refs.slice(0, max).map(formatTimelineScriptureRef);
  const rest = refs.length > max ? ` +${refs.length - max}` : "";
  return shown.join("; ") + rest;
}