import { useCallback, useEffect, useRef, useState } from "react";
import { renderMarkdownPreview } from "../../lib/markdownPreview";
import { noteContentSnapshot, shouldSkipNoteSave } from "../../lib/noteEditorSave";
import type { SpaceItemDetail, SpaceNoteRef, SpaceSummary, VerseRef } from "../../types";
import { formatRefList } from "../../lib/selection";
import { Button } from "../ui";
import { InsertResearchLinkDialog } from "./InsertResearchLinkDialog";

function wrapSelection(
  textarea: HTMLTextAreaElement,
  before: string,
  after: string,
  placeholder?: string,
) {
  const start = textarea.selectionStart;
  const end = textarea.selectionEnd;
  const val = textarea.value;
  const selected = val.slice(start, end) || placeholder || "";
  const next = val.slice(0, start) + before + selected + after + val.slice(end);
  return { next, cursor: start + before.length + selected.length };
}

export function MarkdownNoteEditor({
  item,
  breadcrumb,
  onSave,
  onDone,
  registerSaveHandlers,
  selectedRefs,
  onAttachVerseRefs,
  onNavigateVf,
}: {
  item: SpaceItemDetail;
  breadcrumb?: SpaceSummary[];
  onSave: (
    itemId: string,
    title: string,
    body: string,
    refs?: SpaceNoteRef[],
  ) => Promise<unknown>;
  onDone: () => void;
  registerSaveHandlers?: (flush: () => Promise<void>, cancel: () => void) => void;
  selectedRefs?: VerseRef[];
  onAttachVerseRefs?: (refs: VerseRef[]) => void;
  onNavigateVf?: (uri: string) => void;
}) {
  const [title, setTitle] = useState(item.title ?? "Untitled");
  const [body, setBody] = useState(item.body_markdown ?? "");
  const [mode, setMode] = useState<"edit" | "preview">("edit");
  const [status, setStatus] = useState<"saved" | "saving" | "error" | "dirty" | "unsaved">("saved");
  const [errorDetail, setErrorDetail] = useState<string | null>(null);
  const savedSnapshot = useRef(noteContentSnapshot(item));
  const titleRef = useRef(title);
  const bodyRef = useRef(body);
  const noteRefsRef = useRef(item.note_refs ?? []);
  const timerRef = useRef<number | null>(null);
  const saveGen = useRef(0);
  const bodyAreaRef = useRef<HTMLTextAreaElement>(null);
  const [linkDialogOpen, setLinkDialogOpen] = useState(false);

  titleRef.current = title;
  bodyRef.current = body;
  noteRefsRef.current = item.note_refs ?? noteRefsRef.current;

  const cancelAutosave = useCallback(() => {
    if (timerRef.current != null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
  }, []);

  const persist = useCallback(
    async (opts?: { force?: boolean }) => {
      cancelAutosave();
      const current = { title: titleRef.current, body: bodyRef.current };
      if (!opts?.force && shouldSkipNoteSave(current, savedSnapshot.current)) {
        setStatus("saved");
        return true;
      }
      const gen = ++saveGen.current;
      setStatus("saving");
      setErrorDetail(null);
      try {
        await onSave(item.id, current.title, current.body, noteRefsRef.current);
        if (gen !== saveGen.current) return false;
        savedSnapshot.current = { ...current };
        setStatus("saved");
        return true;
      } catch (e) {
        if (gen !== saveGen.current) return false;
        setStatus("error");
        setErrorDetail(String(e));
        return false;
      }
    },
    [cancelAutosave, item.id, onSave],
  );

  useEffect(() => {
    setTitle(item.title ?? "Untitled");
    setBody(item.body_markdown ?? "");
    savedSnapshot.current = noteContentSnapshot(item);
    setStatus("saved");
    setErrorDetail(null);
    saveGen.current += 1;
    cancelAutosave();
  }, [item.id, cancelAutosave]);

  useEffect(() => {
    registerSaveHandlers?.(
      async () => {
        await persist({ force: true });
      },
      cancelAutosave,
    );
    return () => {
      cancelAutosave();
      registerSaveHandlers?.(async () => {}, () => {});
    };
  }, [persist, cancelAutosave, registerSaveHandlers]);

  useEffect(() => {
    if (status !== "dirty" && status !== "unsaved") return;
    cancelAutosave();
    timerRef.current = window.setTimeout(() => {
      void persist();
    }, 700);
    return cancelAutosave;
  }, [title, body, status, persist, cancelAutosave]);

  useEffect(() => {
    const onBeforeUnload = (e: BeforeUnloadEvent) => {
      const dirty = !shouldSkipNoteSave(
        { title: titleRef.current, body: bodyRef.current },
        savedSnapshot.current,
      );
      if (dirty || status === "saving") {
        e.preventDefault();
      }
    };
    window.addEventListener("beforeunload", onBeforeUnload);
    return () => window.removeEventListener("beforeunload", onBeforeUnload);
  }, [status]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        void persist({ force: true });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [persist]);

  const markDirty = () => {
    setStatus((s) => (s === "saving" ? s : "dirty"));
  };

  const insertFormat = (before: string, after: string, placeholder?: string) => {
    const el = bodyAreaRef.current;
    if (!el) return;
    const { next, cursor } = wrapSelection(el, before, after, placeholder);
    setBody(next);
    markDirty();
    requestAnimationFrame(() => {
      el.focus();
      el.setSelectionRange(cursor, cursor);
    });
  };

  const insertReference = () => {
    if (selectedRefs && selectedRefs.length > 0) {
      const line = `[${formatRefList(selectedRefs)}]\n`;
      setBody((b) => `${b}${b.endsWith("\n") || b.length === 0 ? "" : "\n"}${line}`);
      markDirty();
      return;
    }
    insertFormat("[", "]", "Reference");
  };

  const handleDone = async () => {
    const ok = await persist({ force: true });
    if (ok) onDone();
  };

  return (
    <div className="note-editor" onDragStart={(e) => e.preventDefault()}>
      {breadcrumb && breadcrumb.length > 0 && (
        <nav className="note-editor__crumb" aria-label="Breadcrumb">
          {breadcrumb.map((s, i) => (
            <span key={s.id}>
              {i > 0 && " › "}
              {s.name}
            </span>
          ))}
        </nav>
      )}
      <header className="note-editor__header">
        <input
          className="note-editor__title"
          value={title}
          onChange={(e) => {
            setTitle(e.target.value);
            markDirty();
          }}
          aria-label="Note title"
        />
        <div className="note-editor__toolbar-row">
          <div className="note-editor__modes">
            <Button variant={mode === "edit" ? "primary" : "ghost"} size="sm" onClick={() => setMode("edit")}>
              Edit
            </Button>
            <Button variant={mode === "preview" ? "primary" : "ghost"} size="sm" onClick={() => setMode("preview")}>
              Preview
            </Button>
          </div>
          <span
            className={`note-editor__status ${status === "error" ? "note-editor__status--error" : ""}`}
            aria-live="polite"
          >
            {status === "saving" && "Saving…"}
            {status === "saved" && "Saved"}
            {status === "error" && "Save failed"}
            {(status === "dirty" || status === "unsaved") && "Unsaved changes"}
          </span>
          {status === "error" && (
            <Button variant="ghost" size="sm" onClick={() => void persist({ force: true })}>
              Retry
            </Button>
          )}
          <Button variant="primary" size="sm" onClick={() => void handleDone()}>
            Done
          </Button>
        </div>
      </header>
      {errorDetail && (
        <p className="note-editor__error-detail" role="alert">
          {errorDetail}
        </p>
      )}
      {selectedRefs && selectedRefs.length > 0 && onAttachVerseRefs && (
        <Button
          variant="ghost"
          size="sm"
          style={{ marginBottom: 8, alignSelf: "flex-start" }}
          onClick={() => onAttachVerseRefs(selectedRefs)}
        >
          Attach {selectedRefs.length} selected verse{selectedRefs.length === 1 ? "" : "s"} to note
        </Button>
      )}
      <div className="note-editor__main">
        {mode === "edit" && (
          <div className="note-editor__format" role="toolbar" aria-label="Formatting">
            <button type="button" onClick={() => insertFormat("# ", "")}>
              H1
            </button>
            <button type="button" onClick={() => insertFormat("## ", "")}>
              H2
            </button>
            <button type="button" onClick={() => insertFormat("**", "**", "bold")}>
              Bold
            </button>
            <button type="button" onClick={() => insertFormat("*", "*", "italic")}>
              Italic
            </button>
            <button type="button" onClick={() => insertFormat("- ", "")}>
              List
            </button>
            <button type="button" onClick={() => insertFormat("> ", "")}>
              Quote
            </button>
            <button type="button" onClick={insertReference}>
              Reference
            </button>
            <button type="button" onClick={() => setLinkDialogOpen(true)}>
              Link
            </button>
          </div>
        )}
        {mode === "edit" ? (
          <textarea
            ref={bodyAreaRef}
            className="note-editor__body"
            value={body}
            onChange={(e) => {
              setBody(e.target.value);
              markDirty();
            }}
            placeholder="Markdown notes — headings, **bold**, lists, - [ ] tasks"
            aria-label="Note body"
          />
        ) : (
          <div
            className="note-editor__preview scripture-block"
            dangerouslySetInnerHTML={{ __html: renderMarkdownPreview(body) }}
            onClick={(e) => {
              const t = e.target as HTMLElement;
              if (t.classList.contains("vf-research-link")) {
                e.preventDefault();
                const uri = t.getAttribute("data-vf-uri");
                if (uri && onNavigateVf) onNavigateVf(uri);
              }
            }}
          />
        )}
      </div>
      <InsertResearchLinkDialog
        open={linkDialogOpen}
        onClose={() => setLinkDialogOpen(false)}
        onInsert={(md, ref) => {
          const el = bodyAreaRef.current;
          if (el) {
            const start = el.selectionStart;
            const val = el.value;
            const next = val.slice(0, start) + md + val.slice(el.selectionEnd);
            setBody(next);
          } else {
            setBody((b) => `${b}${b.endsWith("\n") || !b ? "" : "\n"}${md}`);
          }
          if (ref) {
            const exists = noteRefsRef.current.some(
              (r) => r.linked_item_id && r.linked_item_id === ref.linked_item_id,
            );
            if (!exists) noteRefsRef.current = [...noteRefsRef.current, ref];
          }
          markDirty();
        }}
      />
    </div>
  );
}