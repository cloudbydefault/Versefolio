import { Copy, FolderPlus, X } from "lucide-react";
import { Button } from "../ui";

export function SelectionToolbar({
  count,
  label,
  onCopy,
  onClear,
  onAddToSpace,
  onAddToExisting,
  onDragStart,
}: {
  count: number;
  label: string;
  onCopy: () => void;
  onClear: () => void;
  onAddToSpace: () => void;
  onAddToExisting?: () => void;
  onDragStart: (e: React.DragEvent) => void;
}) {
  if (count === 0) return null;
  return (
    <div className="selection-toolbar" role="toolbar" aria-label="Selection actions">
      <span style={{ fontSize: 12, color: "var(--color-text-secondary)" }}>
        {count} selected · {label}
      </span>
      <Button variant="primary" size="sm" onClick={onAddToSpace}>
        <FolderPlus size={14} />
        Add to Space
      </Button>
      {onAddToExisting && (
        <Button variant="ghost" size="sm" onClick={onAddToExisting}>
          Add to existing passage
        </Button>
      )}
      <Button
        variant="ghost"
        size="sm"
        draggable
        onDragStart={onDragStart}
        aria-label="Drag selection to a Space in the sidebar"
      >
        Drag
      </Button>
      <Button variant="ghost" size="sm" onClick={onCopy}>
        <Copy size={14} />
        Copy
      </Button>
      <Button variant="ghost" size="sm" onClick={onClear}>
        <X size={14} />
        Clear
      </Button>
    </div>
  );
}