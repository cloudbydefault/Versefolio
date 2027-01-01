import type { VerseRef } from "../types";

export function editionUnavailableMessage(
  editionId: string,
  installedEditionIds: readonly string[],
): string | null {
  const id = editionId.trim();
  if (!id) return "No edition specified for this scripture reference.";
  if (!installedEditionIds.includes(id)) {
    return `The “${id}” translation is not installed in this library.`;
  }
  return null;
}

export function scriptureTabStateFromRef(ref: VerseRef) {
  return {
    editionId: ref.edition_id,
    osisId: ref.osis_id,
    chapter: ref.chapter,
  };
}

export function vfScriptureUri(ref: VerseRef): string {
  return `vf:scripture/${ref.edition_id}/${ref.osis_id}/${ref.chapter}/${ref.verse}`;
}

export function scriptureNavigationPlan(ref: VerseRef, installedEditionIds: readonly string[]) {
  const error = editionUnavailableMessage(ref.edition_id, installedEditionIds);
  if (error) return { ok: false as const, error };
  return {
    ok: true as const,
    tabScripture: scriptureTabStateFromRef(ref),
    navigate: {
      osisId: ref.osis_id,
      chapter: ref.chapter,
      verse: ref.verse,
      editionId: ref.edition_id,
    },
  };
}

/** Group refs that share one edition-qualified passage open (first ref anchors scroll). */
export function primaryRefForPassageGroup(refs: VerseRef[]): VerseRef | null {
  if (refs.length === 0) return null;
  return [...refs].sort((a, b) => a.verse - b.verse)[0] ?? null;
}