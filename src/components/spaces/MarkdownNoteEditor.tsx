import { useEffect, useRef, useState } from "react";
import { renderMarkdownPreview } from "../../lib/markdownPreview";
import type { SpaceItemDetail, SpaceNoteRef, VerseRef } from "../../types";
import { Button } from "../ui";

export function MarkdownNoteEditor({
  item,
  onSave,
  onDone,
  registerSaveHandlers,
  selectedRefs,
  onAttachVerseRefs,
}: {
  item: SpaceItemDetail;
  onSave: (itemId: string, title: string, body: string, refs?: SpaceNoteRef[]) => Promise<void>;
  onDone: () => void;
  registerSaveHandlers?: (flush: () => Promise<void>, cancel: () => void) => void;
  selectedRefs?: VerseRef[];
  onAttachVerseRefs?: (refs: VerseRef[]) => void;
}) {
  const [title, setTitle] = useState(item.title ?? "Untitled");
  const [body, setBody] = useState(item.body_markdown ?? "");
  const [mode, setMode] = useState<"edit" | "preview">("edit");
  const [status, setStatus] = useState<"saved" | "saving" | "error" | "dirty">("saved");
  const timerRef = useRef<number | null>(null);
  const titleRef = useRef(title);
  const bodyRef = useRef(body);
  titleRef.current = title;
  bodyRef.current = body;

  const cancelAutosave = () => {
    if (timerRef.current != null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
  };

  const flush = async () => {
    cancelAutosave();
    if (status === "saved" && titleRef.current === (item.title ?? "Untitled") && bodyRef.current === (item.body_markdown ?? "")) {
      return;
    }
    setStatus("saving");
    await onSave(item.id, titleRef.current, bodyRef.current, item.note_refs);
    setStatus("saved");
  };

  useEffect(() => {
    setTitle(item.title ?? "Untitled");
    setBody(item.body_markdown ?? "");
    setStatus("saved");
  }, [item.id, item.title, item.body_markdown]);

  useEffect(() => {
    registerSaveHandlers?.(flush, cancelAutosave);
    return () => {
      cancelAutosave();
      registerSaveHandlers?.(async () => {}, () => {});
    };
  }, [item.id, registerSaveHandlers]);

  useEffect(() => {
    if (status !== "dirty") return;
    cancelAutosave();
    timerRef.current = window.setTimeout(() => {
      setStatus("saving");
      void onSave(item.id, titleRef.current, bodyRef.current, item.note_refs)
        .then(() => setStatus("saved"))
        .catch(() => setStatus("error"));
    }, 600);
    return cancelAutosave;
  }, [title, body, status, item.id, item.note_refs, onSave]);

  useEffect(() => {
    const onBeforeUnload = (e: BeforeUnloadEvent) => {
      if (status === "dirty" || status === "saving") {
        e.preventDefault();
      }
    };
    window.addEventListener("beforeunload", onBeforeUnload);
    return () => window.removeEventListener("beforeunload", onBeforeUnload);
  }, [status]);

  return (
    <div className="note-editor" onDragStart={(e) => e.preventDefault()}>
      <header className="note-editor__header">
        <input
          className="note-editor__title"
          value={title}
          onChange={(e) => {
            setTitle(e.target.value);
            setStatus("dirty");
          }}
          aria-label="Note title"
        />
        <div className="note-editor__modes">
          <Button variant={mode === "edit" ? "primary" : "ghost"} size="sm" onClick={() => setMode("edit")}>
            Edit
          </Button>
          <Button variant={mode === "preview" ? "primary" : "ghost"} size="sm" onClick={() => setMode("preview")}>
            Preview
          </Button>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              void flush().then(onDone);
            }}
          >
            Done
          </Button>
        </div>
        <span className="note-editor__status" aria-live="polite">
          {status === "saving" && "Saving…"}
          {status === "saved" && "Saved"}
          {status === "error" && "Save failed"}
          {status === "dirty" && "Unsaved changes"}
        </span>
      </header>
      {selectedRefs && selectedRefs.length > 0 && onAttachVerseRefs && (
        <Button
          variant="ghost"
          size="sm"
          style={{ marginBottom: 8 }}
          onClick={() => onAttachVerseRefs(selectedRefs)}
        >
          Attach {selectedRefs.length} selected verse{selectedRefs.length === 1 ? "" : "s"} to note
        </Button>
      )}
      {mode === "edit" ? (
        <textarea
          className="note-editor__body"
          value={body}
          onChange={(e) => {
            setBody(e.target.value);
            setStatus("dirty");
          }}
          placeholder="Markdown notes — headings, **bold**, lists, - [ ] tasks"
          aria-label="Note body"
        />
      ) : (
        <div
          className="note-editor__preview scripture-block"
          dangerouslySetInnerHTML={{ __html: renderMarkdownPreview(body) }}
        />
      )}
    </div>
  );
}