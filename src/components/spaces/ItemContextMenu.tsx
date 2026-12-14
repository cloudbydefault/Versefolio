import type { SpaceItemDetail } from "../../types";

export function ItemContextMenu({
  x,
  y,
  onClose,
  onMoveUp,
  onMoveDown,
  onRemove,
}: {
  x: number;
  y: number;
  item: SpaceItemDetail;
  onClose: () => void;
  onMoveUp: () => void;
  onMoveDown: () => void;
  onRemove: () => void;
}) {
  return (
    <>
      <div
        style={{ position: "fixed", inset: 0, zIndex: 199 }}
        onClick={onClose}
        onContextMenu={(e) => e.preventDefault()}
      />
      <div className="context-menu" style={{ left: x, top: y, zIndex: 200 }} role="menu">
        <button type="button" onClick={onMoveUp}>
          Move up
        </button>
        <button type="button" onClick={onMoveDown}>
          Move down
        </button>
        <button type="button" className="danger" onClick={onRemove}>
          Remove
        </button>
      </div>
    </>
  );
}