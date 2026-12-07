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
  onVerseClick,
}: {
  editionId: string;
  bookTitle: string;
  chapter: number;
  verses: VerseDetail[];
  selection: Set<string>;
  settings: ReadingSettings;
  onVerseClick: (v: VerseDetail, ev: React.MouseEvent) => void;
}) {
  if (verses.length === 0) {
    return (
      <div className="vf-empty">
        <p className="vf-empty__title">Chapter unavailable</p>
        <p>This chapter is not in the demo fixture. Full library import arrives in milestone 0.1B.</p>
      </div>
    );
  }

  return (
    <div className="reader-wrap">
      <div
        className="reader-column scripture-block"
        style={{
          maxWidth: `${settings.maxWidth}ch`,
          fontSize: `${settings.fontSize}px`,
          lineHeight: settings.lineHeight,
        }}
      >
        <p className="reader-heading">{bookTitle}</p>
        <h1 className="reader-title">Chapter {chapter}</h1>
        {verses.map((v) => {
          const key = verseKey({ edition_id: editionId, osis_id: v.osis_id, chapter: v.chapter, verse: v.verse });
          const dir = detectScriptDirection(v.display_text);
          return (
            <div
              key={key}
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