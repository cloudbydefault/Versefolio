import { useEffect, useState } from "react";
import type { SpaceSummary } from "../../types";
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

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const submit = () => {
    const trimmed = name.trim();
    if (!trimmed || busy) return;
    setBusy(true);
    void Promise.resolve(onCreate(trimmed, description.trim())).finally(() => setBusy(false));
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
        aria-labelledby="create-subspace-title"
        style={{
          width: 400,
          maxWidth: "92vw",
          padding: 16,
          borderRadius: 10,
          border: "1px solid var(--color-border)",
          background: "var(--color-surface)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <h2 id="create-subspace-title" style={{ margin: "0 0 4px", fontSize: 15 }}>
          New Sub-Space
        </h2>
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
        <div style={{ display: "flex", gap: 8, marginTop: 16, justifyContent: "flex-end" }}>
          <Button variant="ghost" disabled={busy} onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" disabled={!name.trim() || busy} onClick={submit}>
            Create
          </Button>
        </div>
      </div>
    </div>
  );
}