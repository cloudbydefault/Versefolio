import { useEffect, useMemo, useRef } from "react";
import type { ReadingSettings } from "../../hooks/useReadingSettings";
import { detectScriptDirection } from "../../lib/scriptDirection";
import type { OlToken, VerseDetail } from "../../types";
import { verseKey } from "../../types";

function tokensByVerse(tokens: OlToken[]) {
  const map = new Map<number, OlToken[]>();
  for (const t of tokens) {
    const list = map.get(t.verse) ?? [];
    list.push(t);
    map.set(t.verse, list);
  }
  for (const list of map.values()) {
    list.sort((a, b) => a.position.localeCompare(b.position));
  }
  return map;
}

export function OlScriptureReader({
  editionId,
  bookTitle,
  chapter,
  verses,
  olTokens,
  selection,
  settings,
  scrollToVerseKey,
  onScrollDone,
  onVerseClick,
  onTokenClick,
}: {
  editionId: string;
  bookTitle: string;
  chapter: number;
  verses: VerseDetail[];
  olTokens: OlToken[];
  selection: Set<string>;
  settings: ReadingSettings;
  scrollToVerseKey?: string | null;
  onScrollDone?: () => void;
  onVerseClick: (v: VerseDetail, ev: React.MouseEvent) => void;
  onTokenClick: (token: OlToken) => void;
}) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const byVerse = useMemo(() => tokensByVerse(olTokens), [olTokens]);
  const mode = settings.readingMode;

  useEffect(() => {
    if (!scrollToVerseKey || !scrollRef.current) return;
    const el = scrollRef.current.querySelector(`[data-verse-key="${scrollToVerseKey}"]`);
    if (el instanceof HTMLElement) {
      el.scrollIntoView({ behavior: "smooth", block: "center" });
      onScrollDone?.();
    }
  }, [scrollToVerseKey, verses, onScrollDone]);

  if (verses.length === 0) {
    return (
      <div className="vf-empty">
        <p className="vf-empty__title">Chapter unavailable</p>
      </div>
    );
  }

  return (
    <div className="reader-wrap" ref={scrollRef}>
      <div
        className="reader-column scripture-block"
        style={{
          maxWidth: `${settings.maxWidth}ch`,
          fontSize: `${
            settings.readingMode === "translation" ? settings.fontSize : settings.olFontSize
          }px`,
          lineHeight: settings.lineHeight,
        }}
      >
        <p className="reader-heading">{bookTitle}</p>
        <h1 className="reader-title reader-title--chapter">Chapter {chapter}</h1>
        {verses.map((v) => {
          const key = verseKey({ edition_id: editionId, osis_id: v.osis_id, chapter: v.chapter, verse: v.verse });
          const tokens = byVerse.get(v.verse) ?? [];
          const trDir = detectScriptDirection(v.display_text);
          const olDir =
            tokens[0]?.language === "heb" || tokens[0]?.language === "arc" ? "rtl" : "ltr";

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
              {mode === "translation" && (
                <p className={`verse-line__text dir-${trDir}`}>{v.display_text}</p>
              )}
              {mode === "original" && tokens.length > 0 && (
                <p className={`verse-line__text dir-${olDir}`}>
                  {tokens.map((t) => (
                    <TokenButton key={t.token_key} token={t} onTokenClick={onTokenClick} />
                  ))}
                </p>
              )}
              {mode === "original" && tokens.length === 0 && (
                <p className="vf-muted">No original-language tokens for this chapter.</p>
              )}
              {mode === "parallel" && (
                <div className="verse-line__parallel">
                  <p className={`verse-line__text dir-${trDir}`}>{v.display_text}</p>
                  {tokens.length > 0 ? (
                    <p className={`verse-line__text verse-line__text--ol dir-${olDir}`}>
                      {tokens.map((t) => (
                        <TokenButton key={t.token_key} token={t} onTokenClick={onTokenClick} />
                      ))}
                    </p>
                  ) : (
                    <p className="vf-muted">—</p>
                  )}
                </div>
              )}
              {mode === "interlinear" && tokens.length > 0 && (
                <InterlinearBlock
                  tokens={tokens}
                  translation={v.display_text}
                  onTokenClick={onTokenClick}
                />
              )}
              {mode === "interlinear" && tokens.length === 0 && (
                <p className={`verse-line__text dir-${trDir}`}>{v.display_text}</p>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}

function TokenButton({
  token,
  onTokenClick,
}: {
  token: OlToken;
  onTokenClick: (t: OlToken) => void;
}) {
  const title = [token.strong_extended, token.gloss_en, token.morphology].filter(Boolean).join(" · ");
  return (
    <button
      type="button"
      className="ol-token"
      title={title || token.surface_text}
      onClick={() => onTokenClick(token)}
    >
      {token.surface_text}
    </button>
  );
}

function InterlinearBlock({
  tokens,
  translation,
  onTokenClick,
}: {
  tokens: OlToken[];
  translation: string;
  onTokenClick: (t: OlToken) => void;
}) {
  const olDir = tokens[0]?.language === "heb" || tokens[0]?.language === "arc" ? "rtl" : "ltr";
  return (
    <div className={`verse-line__interlinear dir-${olDir}`}>
      <div className="verse-line__interlinear-row">
        {tokens.map((t) => (
          <span key={t.token_key} className="interlinear-cell">
            <button type="button" className="ol-token ol-token--stacked" onClick={() => onTokenClick(t)}>
              <span className="interlinear-gloss">{t.gloss_en || t.transliteration || "·"}</span>
              <span className="interlinear-surface">{t.surface_text}</span>
            </button>
          </span>
        ))}
      </div>
      <p className="verse-line__text verse-line__text--gloss-tr">{translation}</p>
    </div>
  );
}