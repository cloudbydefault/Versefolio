import { BookOpen, ChevronDown } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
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
}: {
  editionId: string;
  books: BookInfo[];
  bookLabel: (b: BookInfo) => string;
  osisId: string;
  chapter: number;
  onSelect: (osis: string, ch: number) => void;
}) {
  const [open, setOpen] = useState(false);
  const [tab, setTab] = useState<"OT" | "NT">("OT");
  const [filter, setFilter] = useState("");
  const [draftOsis, setDraftOsis] = useState(osisId);
  const [chapters, setChapters] = useState<ChapterMeta[]>([]);
  const panelRef = useRef<HTMLDivElement>(null);

  const currentBook = books.find((b) => b.osis_id === osisId);

  useEffect(() => {
    if (currentBook?.testament === "NT") setTab("NT");
    else setTab("OT");
  }, [osisId, currentBook?.testament]);

  useEffect(() => {
    if (!open) return;
    setDraftOsis(osisId);
    void api.getBookChapters(editionId, osisId).then(setChapters);
  }, [open, editionId, osisId]);

  useEffect(() => {
    if (!open) return;
    void api.getBookChapters(editionId, draftOsis).then(setChapters);
  }, [draftOsis, editionId, open]);

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return books.filter((b) => {
      if (b.testament !== tab) return false;
      if (!q) return true;
      return bookLabel(b).toLowerCase().includes(q) || b.osis_id.toLowerCase().includes(q);
    });
  }, [books, tab, filter, bookLabel]);

  useEffect(() => {
    if (!open) return;
    const onDoc = (e: MouseEvent) => {
      if (panelRef.current && !panelRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, [open]);

  const onKey = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    },
    [],
  );

  return (
    <div className="book-chapter-popover" ref={panelRef} onKeyDown={onKey}>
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
        <div className="book-chapter-popover__panel" role="dialog" aria-label="Book and chapter">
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
          <div className="book-chapter-popover__chapters" aria-label="Chapters">
            {chapters.map((c) => (
              <button
                key={c.chapter}
                type="button"
                className={
                  draftOsis === osisId && c.chapter === chapter ? "is-current" : ""
                }
                onClick={() => {
                  onSelect(draftOsis, c.chapter);
                  setOpen(false);
                }}
              >
                {c.chapter}
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}