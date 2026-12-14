import { BookOpen, ChevronDown } from "lucide-react";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { api } from "../../api/client";
import type { BookInfo, ChapterMeta } from "../../types";
import { Button, Input } from "../ui";

export function BookChapterPopover({
  editionId,
  books,
  bookLabel,
  osisId,
  chapter,
  onSelect,
  onSelectVerse,
}: {
  editionId: string;
  books: BookInfo[];
  bookLabel: (b: BookInfo) => string;
  osisId: string;
  chapter: number;
  onSelect: (osis: string, ch: number) => void;
  onSelectVerse?: (osis: string, ch: number, verse: number) => void;
}) {
  const [open, setOpen] = useState(false);
  const [tab, setTab] = useState<"OT" | "NT">("OT");
  const [navTab, setNavTab] = useState<"chapter" | "verse">("chapter");
  const [filter, setFilter] = useState("");
  const [draftOsis, setDraftOsis] = useState(osisId);
  const [chapters, setChapters] = useState<ChapterMeta[]>([]);
  const [draftChapter, setDraftChapter] = useState(chapter);
  const [verseLabels, setVerseLabels] = useState<{ verse: number; verse_label: string }[]>([]);
  const rootRef = useRef<HTMLDivElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const [panelStyle, setPanelStyle] = useState<React.CSSProperties>({});

  const currentBook = books.find((b) => b.osis_id === osisId);

  useEffect(() => {
    if (currentBook?.testament === "NT") setTab("NT");
    else setTab("OT");
  }, [osisId, currentBook?.testament]);

  useEffect(() => {
    if (!open) return;
    setDraftOsis(osisId);
    setDraftChapter(chapter);
    setNavTab("chapter");
    void api.getBookChapters(editionId, osisId).then(setChapters);
  }, [open, editionId, osisId, chapter]);

  useEffect(() => {
    if (!open) return;
    void api.getBookChapters(editionId, draftOsis).then(setChapters);
  }, [draftOsis, editionId, open]);

  useEffect(() => {
    if (!open || navTab !== "verse") return;
    void api.getVerseLabels(editionId, draftOsis, draftChapter).then(setVerseLabels);
  }, [draftOsis, draftChapter, editionId, open, navTab]);

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return books.filter((b) => {
      if (b.testament !== tab) return false;
      if (!q) return true;
      return bookLabel(b).toLowerCase().includes(q) || b.osis_id.toLowerCase().includes(q);
    });
  }, [books, tab, filter, bookLabel]);

  useLayoutEffect(() => {
    if (!open) return;
    const root = rootRef.current;
    const panel = panelRef.current;
    const trigger = root?.querySelector("button");
    if (!root || !panel || !trigger) return;

    const margin = 8;
    const tr = trigger.getBoundingClientRect();
    const pw = panel.offsetWidth;
    const ph = panel.offsetHeight;

    let left = tr.left;
    if (left + pw > window.innerWidth - margin) {
      left = Math.max(margin, window.innerWidth - margin - pw);
    }

    let top = tr.bottom + 6;
    if (top + ph > window.innerHeight - margin) {
      top = Math.max(margin, tr.top - ph - 6);
    }

    setPanelStyle({
      position: "fixed",
      top,
      left,
      width: pw,
      maxHeight: Math.min(420, window.innerHeight - margin * 2),
      zIndex: 200,
      visibility: "visible",
    });
  }, [open, filtered.length, chapters.length, verseLabels.length, tab, navTab]);

  useEffect(() => {
    if (!open) return;
    const onDoc = (e: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, [open]);

  const onKey = useCallback((e: React.KeyboardEvent) => {
    if (e.key === "Escape") setOpen(false);
  }, []);

  const openChapter = (book: string, ch: number) => {
    onSelect(book, ch);
    setOpen(false);
  };

  return (
    <div className="book-chapter-popover" ref={rootRef} onKeyDown={onKey}>
      <Button
        variant="ghost"
        size="sm"
        aria-expanded={open}
        aria-haspopup="dialog"
        onClick={() => setOpen((v) => !v)}
      >
        <BookOpen size={14} />
        {currentBook ? bookLabel(currentBook) : osisId} {chapter}
        <ChevronDown size={14} />
      </Button>
      {open && (
        <div
          ref={panelRef}
          className="book-chapter-popover__panel"
          role="dialog"
          aria-label="Book and chapter"
          style={{ ...panelStyle, visibility: panelStyle.visibility ?? "hidden" }}
        >
          <Input
            type="search"
            placeholder="Find a book…"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            autoFocus
          />
          <div className="book-chapter-popover__tabs" role="tablist">
            {(["OT", "NT"] as const).map((t) => (
              <button
                key={t}
                type="button"
                role="tab"
                aria-selected={tab === t}
                className={tab === t ? "is-active" : ""}
                onClick={() => setTab(t)}
              >
                {t === "OT" ? "Old Testament" : "New Testament"}
              </button>
            ))}
          </div>
          <ul className="book-chapter-popover__books">
            {filtered.map((b) => (
              <li key={b.osis_id}>
                <button
                  type="button"
                  className={draftOsis === b.osis_id ? "is-current" : ""}
                  onClick={() => setDraftOsis(b.osis_id)}
                >
                  {bookLabel(b)}
                </button>
              </li>
            ))}
          </ul>
          <div className="book-chapter-popover__tabs" role="tablist">
            <button
              type="button"
              role="tab"
              aria-selected={navTab === "chapter"}
              className={navTab === "chapter" ? "is-active" : ""}
              onClick={() => setNavTab("chapter")}
            >
              Chapter
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={navTab === "verse"}
              className={navTab === "verse" ? "is-active" : ""}
              onClick={() => setNavTab("verse")}
            >
              Go to verse
            </button>
          </div>
          {navTab === "chapter" && (
            <div className="book-chapter-popover__chapters" aria-label="Chapters">
              {chapters.map((c) => (
                <button
                  key={c.chapter}
                  type="button"
                  className={
                    draftOsis === osisId && c.chapter === chapter ? "is-current" : ""
                  }
                  onClick={() => openChapter(draftOsis, c.chapter)}
                >
                  {c.chapter}
                </button>
              ))}
            </div>
          )}
          {navTab === "verse" && (
            <>
              <div className="book-chapter-popover__chapters" aria-label="Chapters for verse picker">
                {chapters.map((c) => (
                  <button
                    key={c.chapter}
                    type="button"
                    className={draftChapter === c.chapter ? "is-current" : ""}
                    onClick={() => setDraftChapter(c.chapter)}
                  >
                    {c.chapter}
                  </button>
                ))}
              </div>
              <div className="book-chapter-popover__chapters" aria-label="Verses">
                {verseLabels.map((v) => (
                  <button
                    key={`${v.verse}-${v.verse_label}`}
                    type="button"
                    title={v.verse_label}
                    onClick={() => {
                      onSelect(draftOsis, draftChapter);
                      onSelectVerse?.(draftOsis, draftChapter, v.verse);
                      setOpen(false);
                    }}
                  >
                    {v.verse_label}
                  </button>
                ))}
              </div>
            </>
          )}
        </div>
      )}
    </div>
  );
}