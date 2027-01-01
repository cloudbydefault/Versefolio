import { Copy, FolderPlus, HandHeart, Highlighter, Link2, X } from "lucide-react";
import { useState } from "react";
import { HIGHLIGHT_COLORS } from "../../types";
import { Button } from "../ui";

export function SelectionToolbar({
  count,
  label,
  onCopy,
  onClear,
  onAddToSpace,
  onAddToExisting,
  onDragStart,
  onHighlight,
  onRemoveHighlight,
  onCrossReferences,
  onAddToPrayerCard,
}: {
  count: number;
  label: string;
  onCopy: () => void;
  onClear: () => void;
  onAddToSpace: () => void;
  onAddToExisting?: () => void;
  onDragStart: (e: React.DragEvent) => void;
  onHighlight?: (color: string) => void;
  onRemoveHighlight?: () => void;
  onCrossReferences?: () => void;
  onAddToPrayerCard?: () => void;
}) {
  const [menuOpen, setMenuOpen] = useState(false);
  if (count === 0) return null;
  return (
    <div className="selection-toolbar" role="toolbar" aria-label="Selection actions">
      <span style={{ fontSize: 12, color: "var(--color-text-secondary)" }}>
        {count} selected · {label}
      </span>
      {onCrossReferences && count === 1 && (
        <Button variant="ghost" size="sm" onClick={onCrossReferences}>
          <Link2 size={14} />
          Cross-references
        </Button>
      )}
      <Button variant="primary" size="sm" onClick={onAddToSpace}>
        <FolderPlus size={14} />
        Add to Space
      </Button>
      {onAddToPrayerCard && (
        <Button variant="ghost" size="sm" onClick={onAddToPrayerCard}>
          <HandHeart size={14} />
          Add to Prayer card
        </Button>
      )}
      {onAddToExisting && (
        <Button variant="ghost" size="sm" onClick={onAddToExisting}>
          Add to existing passage
        </Button>
      )}
      {onHighlight && (
        <div className="selection-toolbar__highlight-menu">
          <Button
            variant="ghost"
            size="sm"
            aria-expanded={menuOpen}
            aria-haspopup="menu"
            onClick={() => setMenuOpen((v) => !v)}
          >
            <Highlighter size={14} />
            Highlight
          </Button>
          {menuOpen && (
            <ul className="selection-toolbar__highlight-popover" role="menu">
              {HIGHLIGHT_COLORS.map((color) => (
                <li key={color} role="none">
                  <button
                    type="button"
                    role="menuitem"
                    className={`highlight-menu-item highlight-menu-item--${color}`}
                    onClick={() => {
                      setMenuOpen(false);
                      onHighlight(color);
                    }}
                  >
                    <span className={`highlight-swatch highlight-swatch--${color}`} aria-hidden />
                    {color}
                  </button>
                </li>
              ))}
              {onRemoveHighlight && (
                <li role="none">
                  <button
                    type="button"
                    role="menuitem"
                    className="highlight-menu-item"
                    onClick={() => {
                      setMenuOpen(false);
                      onRemoveHighlight();
                    }}
                  >
                    Remove highlight
                  </button>
                </li>
              )}
            </ul>
          )}
        </div>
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