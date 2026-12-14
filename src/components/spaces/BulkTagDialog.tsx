import { useState } from "react";
import { ModalFrame } from "../ui/ModalFrame";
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

  const submit = () => {
    if (!tags.trim() || busy) return;
    setBusy(true);
    void Promise.resolve(onApply(tags.trim())).finally(() => setBusy(false));
  };

  return (
    <ModalFrame
      title={`Tag ${count} item${count === 1 ? "" : "s"}`}
      titleId="bulk-tag-title"
      onClose={onClose}
      footer={
        <>
          <Button variant="ghost" disabled={busy} onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" disabled={!tags.trim() || busy} onClick={submit}>
            Apply
          </Button>
        </>
      }
    >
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
    </ModalFrame>
  );
}