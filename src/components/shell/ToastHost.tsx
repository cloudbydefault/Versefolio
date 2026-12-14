import { api } from "../../api/client";
import type { ToastState } from "../../hooks/useVersefolioApp";
import { Button } from "../ui";

export function ToastHost({
  toast,
  onDismiss,
  onRefresh,
}: {
  toast: ToastState;
  onDismiss: () => void;
  onRefresh: () => Promise<void>;
}) {
  if (!toast) return null;
  const tone =
    toast.kind === "message" ? toast.tone ?? "default" : "default";
  return (
    <div
      className={`toast-host ${tone === "error" ? "toast-host--error" : ""} ${tone === "success" ? "toast-host--success" : ""}`}
      role="status"
    >
      <span>{toast.text}</span>
      {toast.kind === "undo" && (
        <Button
          variant="primary"
          size="sm"
          onClick={async () => {
            await api.spacesRestoreItem(toast.item);
            onDismiss();
            await onRefresh();
          }}
        >
          Undo
        </Button>
      )}
      {toast.kind === "undo_bulk" && (
        <Button
          variant="primary"
          size="sm"
          onClick={async () => {
            for (const item of toast.items) {
              await api.spacesRestoreItem(item);
            }
            onDismiss();
            await onRefresh();
          }}
        >
          Undo all
        </Button>
      )}
      <Button variant="ghost" size="sm" onClick={onDismiss}>
        Close
      </Button>
    </div>
  );
}