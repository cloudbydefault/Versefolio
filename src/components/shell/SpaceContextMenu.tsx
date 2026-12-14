import type { SpaceSummary } from "../../types";

export function SpaceContextMenu({
  x,
  y,
  space,
  onClose,
  onOpen,
  onRename,
  onAddChild,
  onDelete,
}: {
  x: number;
  y: number;
  space: SpaceSummary;
  onClose: () => void;
  onOpen: () => void;
  onRename: () => void;
  onAddChild: () => void;
  onDelete: () => void;
}) {
  return (
    <>
      <div
        style={{ position: "fixed", inset: 0, zIndex: 199 }}
        onClick={onClose}
        onContextMenu={(e) => e.preventDefault()}
      />
      <div className="context-menu" style={{ left: x, top: y, zIndex: 200 }} role="menu">
        <button type="button" onClick={onOpen}>
          Open {space.name}
        </button>
        <button type="button" onClick={onRename}>
          Edit details…
        </button>
        <button type="button" onClick={onAddChild}>
          New Sub-Space…
        </button>
        <button type="button" className="danger" onClick={onDelete}>
          Delete Space
        </button>
      </div>
    </>
  );
}