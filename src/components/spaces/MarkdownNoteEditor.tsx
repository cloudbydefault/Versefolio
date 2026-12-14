import { useEffect, useState } from "react";
import { renderMarkdownPreview } from "../../lib/markdownPreview";
import type { SpaceItemDetail } from "../../types";
import { Button } from "../ui";

export function MarkdownNoteEditor({
  item,
  onSave,
  onDone,
}: {
  item: SpaceItemDetail;
  onSave: (itemId: string, title: string, body: string) => Promise<void>;
  onDone: () => void;
}) {
  const [title, setTitle] = useState(item.title ?? "Untitled");
  const [body, setBody] = useState(item.body_markdown ?? "");
  const [mode, setMode] = useState<"edit" | "preview">("edit");
  const [status, setStatus] = useState<"saved" | "saving" | "error" | "dirty">("saved");

  useEffect(() => {
    setTitle(item.title ?? "Untitled");
    setBody(item.body_markdown ?? "");
    setStatus("saved");
  }, [item.id, item.title, item.body_markdown]);

  useEffect(() => {
    if (status !== "dirty") return;
    const t = window.setTimeout(() => {
      setStatus("saving");
      void onSave(item.id, title, body)
        .then(() => setStatus("saved"))
        .catch(() => setStatus("error"));
    }, 600);
    return () => window.clearTimeout(t);
  }, [title, body, status, item.id, onSave]);

  return (
    <div className="note-editor">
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
          <Button
            variant={mode === "edit" ? "primary" : "ghost"}
            size="sm"
            onClick={() => setMode("edit")}
          >
            Edit
          </Button>
          <Button
            variant={mode === "preview" ? "primary" : "ghost"}
            size="sm"
            onClick={() => setMode("preview")}
          >
            Preview
          </Button>
          <Button variant="ghost" size="sm" onClick={onDone}>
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
