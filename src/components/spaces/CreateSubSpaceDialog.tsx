import { useEffect, useState } from "react";
import type { SpaceSummary } from "../../types";
import { ModalFrame } from "../ui/ModalFrame";
import { Button, Input, Label } from "../ui";

export function CreateSubSpaceDialog({
  parent,
  onClose,
  onCreate,
}: {
  parent: SpaceSummary;
  onClose: () => void;
  onCreate: (name: string, description: string) => void | Promise<void>;
}) {
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    setName("");
    setDescription("");
    setBusy(false);
  }, [parent.id]);

  const submit = () => {
    const trimmed = name.trim();
    if (!trimmed || busy) return;
    setBusy(true);
    void Promise.resolve(onCreate(trimmed, description.trim())).finally(() => setBusy(false));
  };

  return (
    <ModalFrame
      title="New Sub-Space"
      titleId="create-subspace-title"
      onClose={onClose}
      footer={
        <>
          <Button variant="ghost" disabled={busy} onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" disabled={!name.trim() || busy} onClick={submit}>
            Create
          </Button>
        </>
      }
    >
      <p style={{ margin: "0 0 12px", fontSize: 12, color: "var(--color-text-secondary)" }}>
        Parent: <strong>{parent.name}</strong>
      </p>
      <Label htmlFor="subspace-name">Name</Label>
      <Input
        id="subspace-name"
        autoFocus
        value={name}
        disabled={busy}
        onChange={(e) => setName(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            submit();
          }
        }}
      />
      <div style={{ marginTop: 12 }}>
        <Label htmlFor="subspace-desc">
          Description <span style={{ fontWeight: 400, color: "var(--color-text-tertiary)" }}>(optional)</span>
        </Label>
      </div>
      <Input
        id="subspace-desc"
        value={description}
        disabled={busy}
        onChange={(e) => setDescription(e.target.value)}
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