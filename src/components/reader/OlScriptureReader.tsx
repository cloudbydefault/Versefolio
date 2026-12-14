import { useEffect, useMemo, useRef } from "react";
import type { ReadingSettings } from "../../hooks/useReadingSettings";
import {
  segmentDisplayText,
  wordsMatch,
} from "../../lib/displayTextSegments";
import { detectScriptDirection } from "../../lib/scriptDirection";
import type { OlToken, TranslationWordAnnotation, VerseDetail } from "../../types";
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
  translationAnnotations,
  selection,
  highlightByVerse,
  settings,
  scrollToVerseKey,
  onScrollDone,
  onVerseClick,
  onTokenClick,
  onAnnotatedWordClick,
}: {
  editionId: string;
  bookTitle: string;
  chapter: number;
  verses: VerseDetail[];
  olTokens: OlToken[];
  translationAnnotations: TranslationWordAnnotation[];
  selection: Set<string>;
  highlightByVerse?: Map<number, string>;
  settings: ReadingSettings;
  scrollToVerseKey?: string | null;
  onScrollDone?: () => void;
  onVerseClick: (v: VerseDetail, ev: React.MouseEvent) => void;
  onTokenClick: (token: OlToken) => void;
  onAnnotatedWordClick: (ann: TranslationWordAnnotation) => void;
}) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const byVerse = useMemo(() => tokensByVerse(olTokens), [olTokens]);
  const annByVerse = useMemo(() => {
    const map = new Map<string, TranslationWordAnnotation[]>();
    for (const a of translationAnnotations) {
      const key = a.verse_label;
      const list = map.get(key) ?? [];
      list.push(a);
      map.set(key, list);
    }
    for (const list of map.values()) {
      list.sort((a, b) => a.word_index - b.word_index);
    }
    return map;
  }, [translationAnnotations]);
  const mode = settings.readingMode;

  useEffect(() => {
    if (!scrollToVerseKey || !scrollRef.current) return;
    const el = scrollRef.current.querySelector(`[data-verse-key="${scrollToVerseKey}"]`);
    if (el instanceof HTMLElement) {
      el.scrollIntoView({ behavior: "smooth", block: "center" });
      onScrollDone?.();
    }
  }, [scrollToVerseKey, onScrollDone]);

  useEffect(() => {
    if (scrollToVerseKey || !scrollRef.current) return;
    scrollRef.current.scrollTop = 0;
  }, [chapter, editionId, verses, scrollToVerseKey]);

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
          const hlColor = highlightByVerse?.get(v.verse);

          return (
            <div
              key={key}
              data-verse-key={key}
              className={[
                "verse-line",
                selection.has(key) ? "verse-line--selected" : "",
                hlColor ? `verse-line--highlight verse-line--highlight-${hlColor}` : "",
              ]
                .filter(Boolean)
                .join(" ")}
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
              {mode === "strongs" && (
                <StrongsVerseText
                  verse={v}
                  annotations={
                    annByVerse.get(String(v.verse_label ?? v.verse)) ?? []
                  }
                  showNumbers={settings.showStrongNumbers}
                  dir={trDir}
                  onAnnotatedWordClick={onAnnotatedWordClick}
                />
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
      onClick={(e) => {
        e.stopPropagation();
        onTokenClick(token);
      }}
    >
      {token.surface_text}
    </button>
  );
}

function StrongsVerseText({
  verse,
  annotations,
  showNumbers,
  dir,
  onAnnotatedWordClick,
}: {
  verse: VerseDetail;
  annotations: TranslationWordAnnotation[];
  showNumbers: boolean;
  dir: "ltr" | "rtl";
  onAnnotatedWordClick: (ann: TranslationWordAnnotation) => void;
}) {
  const segments = useMemo(
    () => segmentDisplayText(verse.display_text),
    [verse.display_text],
  );
  const byWordIndex = useMemo(() => {
    const map = new Map<number, TranslationWordAnnotation>();
    for (const a of annotations) {
      if (!a.surface.includes("\\")) {
        map.set(a.word_index, a);
      }
    }
    return map;
  }, [annotations]);

  return (
    <p className={`verse-line__text verse-line__text--strongs dir-${dir}`}>
      {segments.map((seg, i) => {
        if (seg.kind === "text") {
          return <span key={`t-${i}`}>{seg.text}</span>;
        }
        const ann = byWordIndex.get(seg.wordIndex);
        const verified = ann && wordsMatch(seg.text, ann.surface);
        if (verified && ann) {
          const ids = ann.strong_ids.split(/[,/]/).map((s) => s.trim()).filter(Boolean);
          const primary = ids[0] ?? "";
          return (
            <button
              key={`w-${seg.wordIndex}-${i}`}
              type="button"
              className="strongs-word"
              title={ids.length > 1 ? ids.join(" · ") : primary || ann.strong_ids}
              onClick={(e) => {
                e.stopPropagation();
                onAnnotatedWordClick(ann);
              }}
            >
              {seg.text}
              {showNumbers && primary ? (
                <span className="strongs-word__id">{primary}</span>
              ) : null}
            </button>
          );
        }
        return <span key={`w-${seg.wordIndex}-${i}`}>{seg.text}</span>;
      })}
    </p>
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