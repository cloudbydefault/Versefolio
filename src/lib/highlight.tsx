import type { ReactNode } from "react";

function normalizeLatin(input: string): string {
  return input
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase();
}

/** Highlights a Latin-script query within display text (search UI only). */
export function highlightLatinText(text: string, query: string): ReactNode {
  const q = query.trim();
  if (!q || q.includes(":")) return text;

  let start = text.toLowerCase().indexOf(q.toLowerCase());
  let matchLen = q.length;

  if (start < 0) {
    const normText = normalizeLatin(text);
    const normQuery = normalizeLatin(q);
    const normStart = normText.indexOf(normQuery);
    if (normStart < 0) return text;
  start = mapNormalizedIndex(text, normStart);
    matchLen = mapNormalizedEnd(text, start, normQuery.length) - start;
  }

  const before = text.slice(0, start);
  const match = text.slice(start, start + matchLen);
  const after = text.slice(start + matchLen);
  return (
    <>
      {before}
      <mark className="vf-mark">{match}</mark>
      {after}
    </>
  );
}

function mapNormalizedIndex(text: string, targetNormIndex: number): number {
  let normIdx = 0;
  for (let i = 0; i < text.length; i++) {
    if (normIdx >= targetNormIndex) return i;
    normIdx += normalizeLatin(text[i]).length;
  }
  return text.length;
}

function mapNormalizedEnd(text: string, start: number, normLen: number): number {
  let normIdx = 0;
  let i = start;
  while (i < text.length && normIdx < normLen) {
    normIdx += normalizeLatin(text[i]).length;
    i += 1;
  }
  return i;
}