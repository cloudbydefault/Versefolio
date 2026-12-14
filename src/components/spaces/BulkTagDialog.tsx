import { useEffect, useState } from "react";
import { Button, Input, Label } from "../ui";

export function BulkTagDialog({
  count,
  onClose,
  onApply,
}: {
  count: number;
  onClose: () => void;
  onApply: (tags: string) => void | Promise<void>;
}) {
  const [tags, setTags] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const submit = () => {
    if (!tags.trim() || busy) return;
    setBusy(true);
    void Promise.resolve(onApply(tags.trim())).finally(() => setBusy(false));
  };

  return (
    <div
      className="vf-modal-backdrop"
      role="presentation"
      style={{
        position: "fixed",
        inset: 0,
        background: "rgba(0,0,0,0.35)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        zIndex: 300,
      }}
      onClick={onClose}
    >
      <div
        className="vf-modal-card"
        role="dialog"
        aria-modal="true"
        aria-labelledby="bulk-tag-title"
        style={{
          width: 360,
          maxWidth: "92vw",
          padding: 16,
          borderRadius: 10,
          border: "1px solid var(--color-border)",
          background: "var(--color-surface)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <h2 id="bulk-tag-title" style={{ margin: "0 0 12px", fontSize: 15 }}>
          Tag {count} item{count === 1 ? "" : "s"}
        </h2>
        <Label htmlFor="bulk-tag-input">Tags (comma-separated)</Label>
        <Input
          id="bulk-tag-input"
          autoFocus
          value={tags}
          disabled={busy}
          onChange={(e) => setTags(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              submit();
            }
          }}
        />
        <div style={{ display: "flex", gap: 8, marginTop: 16, justifyContent: "flex-end" }}>
          <Button variant="ghost" disabled={busy} onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" disabled={!tags.trim() || busy} onClick={submit}>
            Apply
          </Button>
        </div>
      </div>
    </div>
  );
}