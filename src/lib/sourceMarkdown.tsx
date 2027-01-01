import type { ReactNode } from "react";
import { scriptureRefFromTheographicHref } from "./openbibleRef";
import { parseVfUri } from "./vfUri";

export type ScriptureLinkTarget = {
  editionId?: string;
  osisId: string;
  chapter: number;
  verse: number;
};

const LINK_RE = /\[([^\]]+)\]\(([^)]+)\)/g;
const BOLD_RE = /\*\*(.+?)\*\*/g;

export function plainTextFromSourceMarkdown(src: string): string {
  return src
    .replace(LINK_RE, "$1")
    .replace(BOLD_RE, "$1")
    .replace(/\*(.+?)\*/g, "$1")
    .replace(/^#+\s+/gm, "")
    .replace(/\s+/g, " ")
    .trim();
}

function resolveScriptureHref(href: string, label: string): ScriptureLinkTarget | null {
  const trimmed = href.trim();
  if (trimmed.startsWith("vf:")) {
    const t = parseVfUri(trimmed);
    if (t?.kind === "scripture") {
      return {
        editionId: t.editionId,
        osisId: t.osisId,
        chapter: t.chapter,
        verse: t.verse,
      };
    }
    return null;
  }
  const fromTheo = scriptureRefFromTheographicHref(trimmed);
  if (fromTheo) {
    return { osisId: fromTheo.osisId, chapter: fromTheo.chapter, verse: fromTheo.verse };
  }
  if (/^[A-Za-z0-9.]+\.[0-9]+\.[0-9]+/.test(label)) {
    return scriptureRefFromTheographicHref(label);
  }
  return null;
}

function renderInline(
  text: string,
  onScripture?: (t: ScriptureLinkTarget, label: string, ev: React.MouseEvent) => void,
): ReactNode[] {
  const nodes: ReactNode[] = [];
  let last = 0;
  const re = /\[([^\]]+)\]\(([^)]+)\)|\*\*(.+?)\*\*/g;
  let m: RegExpExecArray | null;
  while ((m = re.exec(text))) {
    if (m.index > last) nodes.push(text.slice(last, m.index));
    if (m[1] != null && m[2] != null) {
      const label = m[1];
      const href = m[2];
      const target = resolveScriptureHref(href, label);
      if (target && onScripture) {
        nodes.push(
          <button
            key={`${m.index}-${label}`}
            type="button"
            className="vf-link vf-research-link"
            onClick={(ev) => onScripture(target, label, ev)}
          >
            {label}
          </button>,
        );
      } else {
        nodes.push(label);
      }
    } else if (m[3] != null) {
      nodes.push(<strong key={`b-${m.index}`}>{m[3]}</strong>);
    }
    last = m.index + m[0].length;
  }
  if (last < text.length) nodes.push(text.slice(last));
  return nodes;
}

export function SourceDescription({
  text,
  className = "explorer-profile__desc",
  onScripture,
}: {
  text: string;
  className?: string;
  onScripture?: (t: ScriptureLinkTarget, label: string, ev: React.MouseEvent) => void;
}) {
  const paragraphs = text.split(/\n{2,}/).map((p) => p.trim()).filter(Boolean);
  return (
    <div className={className}>
      {paragraphs.map((para, i) => (
        <p key={i}>{renderInline(para, onScripture)}</p>
      ))}
    </div>
  );
}