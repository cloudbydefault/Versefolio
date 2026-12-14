import { useEffect, useState } from "react";
import { Button, Input, Label } from "../ui";

export function CreateSpaceDialog({
  open,
  captureAfterCreate,
  onClose,
  onCreate,
}: {
  open: boolean;
  captureAfterCreate: boolean;
  onClose: () => void;
  onCreate: (name: string, capture: boolean) => void;
}) {
  const [name, setName] = useState("");

  useEffect(() => {
    if (open) setName("");
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="vf-modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="create-space-title"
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
        style={{
          width: 360,
          padding: 16,
          borderRadius: 10,
          border: "1px solid var(--color-border)",
          background: "var(--color-surface)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <h2 id="create-space-title" style={{ margin: "0 0 12px", fontSize: 15 }}>
          New Space
        </h2>
        <Label htmlFor="space-new-name">Name</Label>
        <Input
          id="space-new-name"
          autoFocus
          value={name}
          onChange={(e) => setName(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && name.trim()) onCreate(name.trim(), captureAfterCreate);
          }}
        />
        <div style={{ display: "flex", gap: 8, marginTop: 16, justifyContent: "flex-end" }}>
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            disabled={!name.trim()}
            onClick={() => onCreate(name.trim(), captureAfterCreate)}
          >
            Create
          </Button>
        </div>
      </div>
    </div>
  );
}