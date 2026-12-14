import { plainTextFromSourceMarkdown } from "./sourceMarkdown";
import { parseVfUri } from "./vfUri";

/** Strip SQLite FTS5 snippet highlight wrappers (built with char(60) delimiters). */
export function stripFtsHighlightMarkers(snippet: string): string {
  return snippet.replace(/[<>]/g, "");
}

/** Readable one-line preview for knowledge hits (no raw markdown / vf URLs). */
export function formatKnowledgeSnippet(snippet: string): string {
  let s = stripFtsHighlightMarkers(snippet);
  s = s.replace(/\[([^\]]+)\]\(vf:[^)]+\)/g, "$1");
  s = s.replace(/vf:[^\s]+/g, "");
  return plainTextFromSourceMarkdown(s).replace(/\s+/g, " ").trim();
}

export function formatKnowledgeRefLabel(refLabel: string, title: string): string | null {
  const label = refLabel.trim();
  if (!label) return null;
  if (title.includes(label)) return null;
  return label;
}

export function titleWithoutRedundantBreadcrumb(title: string): string {
  const parts = title.split(" › ").map((p) => p.trim()).filter(Boolean);
  if (parts.length < 2) return title;
  const last = parts[parts.length - 1]!;
  const prev = parts[parts.length - 2]!;
  if (last === prev) return parts.slice(0, -1).join(" › ");
  return title;
}

export function describeVfUriInPlainText(raw: string): string {
  const t = parseVfUri(raw);
  if (!t) return raw;
  switch (t.kind) {
    case "scripture":
      return `${t.osisId} ${t.chapter}:${t.verse}`;
    case "person":
    case "place":
    case "event":
      return t.entityId;
    default:
      return raw;
  }
}