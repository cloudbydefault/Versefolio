import { useEffect, useRef } from "react";
import { detectScriptDirection } from "../../lib/scriptDirection";
import type { ReadingSettings } from "../../hooks/useReadingSettings";
import type { VerseDetail } from "../../types";
import { verseKey } from "../../types";

export function ScriptureReader({
  editionId,
  bookTitle,
  chapter,
  verses,
  selection,
  settings,
  scrollToVerseKey,
  onScrollDone,
  onVerseClick,
}: {
  editionId: string;
  bookTitle: string;
  chapter: number;
  verses: VerseDetail[];
  selection: Set<string>;
  settings: ReadingSettings;
  scrollToVerseKey?: string | null;
  onScrollDone?: () => void;
  onVerseClick: (v: VerseDetail, ev: React.MouseEvent) => void;
}) {
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!scrollToVerseKey || !scrollRef.current) return;
    const el = scrollRef.current.querySelector(`[data-verse-key="${scrollToVerseKey}"]`);
    if (el instanceof HTMLElement) {
      el.scrollIntoView({ behavior: "smooth", block: "center" });
      el.classList.add("verse-line--focus");
      onScrollDone?.();
    }
  }, [scrollToVerseKey, verses, onScrollDone]);
  if (verses.length === 0) {
    return (
      <div className="vf-empty">
        <p className="vf-empty__title">Chapter unavailable</p>
        <p>This chapter is not available in the active library edition.</p>
      </div>
    );
  }

  return (
    <div className="reader-wrap" ref={scrollRef}>
      <div
        className="reader-column scripture-block"
        style={{
          maxWidth: `${settings.maxWidth}ch`,
          fontSize: `${settings.fontSize}px`,
          lineHeight: settings.lineHeight,
        }}
      >
        <p className="reader-heading">{bookTitle}</p>
        <h1 className="reader-title reader-title--chapter">Chapter {chapter}</h1>
        {verses.map((v) => {
          const key = verseKey({ edition_id: editionId, osis_id: v.osis_id, chapter: v.chapter, verse: v.verse });
          const dir = detectScriptDirection(v.display_text);
          return (
            <div
              key={key}
              data-verse-key={key}
              className={`verse-line ${selection.has(key) ? "verse-line--selected" : ""}`}
              style={{ marginBottom: `${settings.verseSpacing}em` }}
            >
              <button
                type="button"
                className="verse-line__num"
                aria-pressed={selection.has(key)}
                onClick={(e) => onVerseClick(v, e)}
              >
                {v.verse}
              </button>
              <p className={`verse-line__text dir-${dir}`}>{v.display_text}</p>
            </div>
          );
        })}
      </div>
    </div>
  );
}