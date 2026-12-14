import { ChevronDown, ChevronRight, FolderKanban, GripVertical } from "lucide-react";
import { useMemo, useRef } from "react";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { readDndPayload, writeDndPayload } from "../../lib/dndPayload";
import { dropTargetValid } from "../../lib/dndSession";
import { autoScrollNearEdge } from "../../lib/sidebarAutoScroll";
import { buildSpaceTree, isDescendantSpace, type SpaceTreeNode } from "../../lib/spacesTree";

type App = ReturnType<typeof useVersefolioApp>;

export function SpacesTree({
  app,
  scrollRef,
  onOpenSpace,
}: {
  app: App;
  scrollRef?: React.RefObject<HTMLElement | null>;
  onOpenSpace?: (spaceId: string) => void;
}) {
  const tree = useMemo(() => buildSpaceTree(app.spaces), [app.spaces]);

  const onDropSpace = (targetId: string, e: React.DragEvent) => {
    e.preventDefault();
    app.setDragOverSpaceId(null);
    app.setDragOverInvalidSpaceId(null);
    const payload = readDndPayload(e.dataTransfer);
    if (!payload) return;
    if (
      !dropTargetValid(payload, { type: "space", spaceId: targetId }, {
        activeSpaceId: app.activeSpaceId,
        isDescendantSpace: (a, b) => isDescendantSpace(app.spaces, a, b),
      })
    ) {
      return;
    }
    if (payload.kind === "verses") {
      void app.onDropVersesPayload(targetId, payload.refs);
    } else if (payload.kind === "space_items") {
      void app.moveItemsToSpace(targetId, payload.itemIds, payload.mode);
    } else if (payload.kind === "space") {
      void app.moveSpaceNode(payload.spaceId, targetId);
    }
  };

  const onTreeDragOver = (e: React.DragEvent) => {
    if (scrollRef?.current) autoScrollNearEdge(scrollRef.current, e.clientY);
  };

  return (
    <div className="spaces-tree" role="tree" aria-label="Spaces" onDragOver={onTreeDragOver}>
      {tree.length === 0 ? (
        <p style={{ padding: "8px 12px", color: "var(--color-text-tertiary)", fontSize: 12 }}>
          Create a Space to collect passages while you read or search.
        </p>
      ) : (
        tree.map((node) => (
          <SpaceTreeNodeRow
            key={node.space.id}
            node={node}
            depth={0}
            app={app}
            onDropSpace={onDropSpace}
            onOpenSpace={onOpenSpace}
          />
        ))
      )}
    </div>
  );
}

function SpaceTreeNodeRow({
  node,
  depth,
  app,
  onDropSpace,
  onOpenSpace,
}: {
  node: SpaceTreeNode;
  depth: number;
  app: App;
  onDropSpace: (id: string, e: React.DragEvent) => void;
  onOpenSpace?: (spaceId: string) => void;
}) {
  const { space } = node;
  const expanded = space.is_expanded !== false;
  const hasChildren = node.children.length > 0;
  const hoverTimer = useRef<number | null>(null);

  const clearHover = () => {
    if (hoverTimer.current != null) {
      window.clearTimeout(hoverTimer.current);
      hoverTimer.current = null;
    }
  };

  const evaluateDrop = (e: React.DragEvent) => {
    const payload = readDndPayload(e.dataTransfer);
    if (!payload && e.dataTransfer.types.length === 0) return;
    const p =
      payload ??
      (e.dataTransfer.types.includes("application/vnd.versefolio.verse-refs+json")
        ? { kind: "verses" as const, refs: [] }
        : null);
    const valid =
      p &&
      dropTargetValid(p, { type: "space", spaceId: space.id }, {
        activeSpaceId: app.activeSpaceId,
        isDescendantSpace: (a, b) => isDescendantSpace(app.spaces, a, b),
      });
    if (valid) {
      app.setDragOverSpaceId(space.id);
      app.setDragOverInvalidSpaceId(null);
    } else if (p) {
      app.setDragOverInvalidSpaceId(space.id);
      app.setDragOverSpaceId(null);
    }
  };

  const dropClass =
    app.dragOverSpaceId === space.id
      ? "space-row--drop"
      : app.dragOverInvalidSpaceId === space.id
        ? "space-row--drop-invalid"
        : "";

  return (
    <div role="treeitem" aria-expanded={hasChildren ? expanded : undefined}>
      <TreeRow
        className={`space-row ${app.activeSpaceId === space.id ? "space-row--active" : ""} ${dropClass}`}
        style={{ paddingLeft: 8 + depth * 14 }}
        draggable
        onDragStart={(e) => {
          writeDndPayload(e.dataTransfer, { kind: "space", spaceId: space.id }, space.name);
        }}
        onClick={() => void (onOpenSpace ? onOpenSpace(space.id) : app.selectSpace(space.id))}
        onContextMenu={(e) => app.openSpaceContextMenu(space, e.clientX, e.clientY)}
        onDragOver={(e) => {
          if (!e.dataTransfer.types.length) return;
          e.preventDefault();
          e.dataTransfer.dropEffect = "move";
          evaluateDrop(e);
          if (!expanded && hasChildren) {
            if (hoverTimer.current == null) {
              hoverTimer.current = window.setTimeout(() => {
                void app.setSpaceExpanded(space.id, true);
              }, 450);
            }
          }
        }}
        onDragLeave={() => {
          clearHover();
          app.setDragOverSpaceId(null);
          app.setDragOverInvalidSpaceId(null);
        }}
        onDrop={(e) => {
          clearHover();
          onDropSpace(space.id, e);
        }}
      >
        {hasChildren ? (
          <button
            type="button"
            className="spaces-tree__disclosure"
            aria-label={expanded ? "Collapse" : "Expand"}
            onClick={(e) => {
              e.stopPropagation();
              void app.setSpaceExpanded(space.id, !expanded);
            }}
          >
            {expanded ? <ChevronDown size={12} /> : <ChevronRight size={12} />}
          </button>
        ) : (
          <span className="spaces-tree__disclosure spaces-tree__disclosure--spacer" />
        )}
        <GripVertical size={12} className="spaces-tree__handle" aria-hidden />
        <FolderKanban size={14} strokeWidth={1.75} aria-hidden />
        <span className="spaces-tree__label">{space.name}</span>
        <span className="space-row__meta">
          {(space.item_count ?? 0) + (space.child_count ?? 0) > 0
            ? `${space.item_count ?? 0}${(space.child_count ?? 0) > 0 ? `·${space.child_count}` : ""}`
            : ""}
        </span>
      </TreeRow>
      {hasChildren && expanded &&
        node.children.map((ch) => (
          <SpaceTreeNodeRow
            key={ch.space.id}
            node={ch}
            depth={depth + 1}
            app={app}
            onDropSpace={onDropSpace}
            onOpenSpace={onOpenSpace}
          />
        ))}
    </div>
  );
}

function TreeRow({
  className,
  style,
  children,
  ...rest
}: React.HTMLAttributes<HTMLDivElement> & { className?: string }) {
  return (
    <div className={className} style={{ display: "flex", alignItems: "center", gap: 4, ...style }} {...rest}>
      {children}
    </div>
  );
}