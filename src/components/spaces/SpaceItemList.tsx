import { GripVertical } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { readDndPayload, writeDndPayload } from "../../lib/dndPayload";
import { renderMarkdownPreview } from "../../lib/markdownPreview";
import { reorderItemIds, moveItemByDelta } from "../../lib/reorderSpaceItems";
import type { SpaceItemDetail } from "../../types";
import { verseKey } from "../../types";
import { Button } from "../ui";

type App = ReturnType<typeof useVersefolioApp>;

export function SpaceItemList({
  app,
  spaceId,
  items,
  displayItems,
}: {
  app: App;
  spaceId: string;
  items: SpaceItemDetail[];
  displayItems: SpaceItemDetail[];
}) {
  const fullOrder = items.map((i) => i.id);
  const [insertBeforeId, setInsertBeforeId] = useState<string | "end" | null>(null);
  const [draggingIds, setDraggingIds] = useState<string[] | null>(null);
  const [dragCopy, setDragCopy] = useState(false);
  const reorderEnabled = app.spaceItemFilter === "all";

  const applyReorder = useCallback(
    async (next: string[]) => {
      try {
        await app.reorderSpaceItems(next);
      } catch (e) {
        app.setToast({ kind: "message", text: String(e), tone: "error" });
      }
    },
    [app],
  );

  useEffect(() => {
    if (!draggingIds) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setDraggingIds(null);
        setInsertBeforeId(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [draggingIds]);

  const startReorderDrag = (e: React.DragEvent, item: SpaceItemDetail) => {
    if (!reorderEnabled) {
      e.preventDefault();
      return;
    }
    e.stopPropagation();
    const ids =
      app.selectedItemIds.includes(item.id) && app.selectedItemIds.length > 0
        ? app.selectedItemIds
        : [item.id];
    setDraggingIds(ids);
    setDragCopy(e.altKey);
    writeDndPayload(
      e.dataTransfer,
      { kind: "space_items", itemIds: ids, mode: e.altKey ? "copy" : "move" },
      `${ids.length} item${ids.length === 1 ? "" : "s"} — reorder${e.altKey ? " (copy)" : ""}`,
    );
  };

  const onListDrop = (e: React.DragEvent) => {
    e.preventDefault();
    const payload = readDndPayload(e.dataTransfer);
    if (payload?.kind === "verses") {
      void app.onDropVersesPayload(spaceId, payload.refs);
      return;
    }
    if (draggingIds && reorderEnabled) {
      const before = insertBeforeId === "end" ? null : insertBeforeId;
      const next = reorderItemIds(fullOrder, draggingIds, before);
      void applyReorder(next);
    }
    setDraggingIds(null);
    setInsertBeforeId(null);
  };

  return (
    <div
      className="capture-list space-item-list"
      onDragOver={(e) => {
        e.preventDefault();
        if (draggingIds) e.dataTransfer.dropEffect = "move";
      }}
      onDrop={onListDrop}
    >
      {!reorderEnabled && (
        <p className="vf-hint" style={{ padding: "0 0 8px" }}>
          Switch to <strong>All</strong> to reorder items.
        </p>
      )}
      {displayItems.length === 0 ? (
        <div className="vf-empty vf-empty--drop">
          <p className="vf-empty__title">No items yet</p>
          <p>Drag verses, lexicon entries, or notes here — or use Add to Space while reading.</p>
        </div>
      ) : (
        displayItems.map((item) => (
          <div key={item.id} className="space-item-list__slot">
            <DropIndicator
              active={insertBeforeId === item.id}
              onDragOver={(e) => {
                if (!draggingIds) return;
                e.preventDefault();
                setInsertBeforeId(item.id);
              }}
            />
            <SpaceItemCard
              item={item}
              app={app}
              selected={app.selectedItemIds.includes(item.id)}
              onSelect={(ev) => {
                if (ev.metaKey || ev.ctrlKey) {
                  app.setSelectedItemIds((prev) =>
                    prev.includes(item.id) ? prev.filter((x) => x !== item.id) : [...prev, item.id],
                  );
                } else {
                  app.setSelectedItemIds([item.id]);
                }
              }}
              onHandleDragStart={(e) => startReorderDrag(e, item)}
              onHandleDragEnd={() => {
                setDraggingIds(null);
                setInsertBeforeId(null);
              }}
              onMoveUp={() => void applyReorder(moveItemByDelta(fullOrder, [item.id], -1))}
              onMoveDown={() => void applyReorder(moveItemByDelta(fullOrder, [item.id], 1))}
            />
          </div>
        ))
      )}
      <DropIndicator
        active={insertBeforeId === "end"}
        onDragOver={(e) => {
          if (!draggingIds) return;
          e.preventDefault();
          setInsertBeforeId("end");
        }}
      />
      {draggingIds && (
        <p className="vf-drag-hint" role="status">
          {dragCopy ? "Copy mode (Alt)" : "Move"} — {draggingIds.length} selected. Press Esc to cancel.
        </p>
      )}
    </div>
  );
}

function DropIndicator({
  active,
  onDragOver,
}: {
  active: boolean;
  onDragOver: (e: React.DragEvent) => void;
}) {
  return (
    <div
      className={`space-item-drop-indicator ${active ? "space-item-drop-indicator--active" : ""}`}
      onDragOver={onDragOver}
      aria-hidden
    />
  );
}

function SpaceItemCard({
  item,
  app,
  selected,
  onSelect,
  onHandleDragStart,
  onHandleDragEnd,
  onMoveUp,
  onMoveDown,
}: {
  item: SpaceItemDetail;
  app: App;
  selected: boolean;
  onSelect: (ev: React.MouseEvent) => void;
  onHandleDragStart: (e: React.DragEvent) => void;
  onHandleDragEnd: () => void;
  onMoveUp: () => void;
  onMoveDown: () => void;
}) {
  return (
    <article
      className={`capture-card ${selected ? "capture-card--selected" : ""}`}
      onClick={onSelect}
      onContextMenu={(e) => {
        e.preventDefault();
        app.openItemContextMenu(item, e.clientX, e.clientY);
      }}
    >
      <button
        type="button"
        className="capture-card__handle"
        aria-label="Drag to reorder or move to another Space"
        draggable
        onDragStart={onHandleDragStart}
        onDragEnd={onHandleDragEnd}
      >
        <GripVertical size={14} />
      </button>
      {item.item_kind === "note" && (
        <>
          <h3>{item.title ?? "Untitled note"}</h3>
          <div
            className="capture-card__note-preview"
            dangerouslySetInnerHTML={{
              __html: renderMarkdownPreview((item.body_markdown ?? "").slice(0, 400)),
            }}
          />
          <Button
            variant="ghost"
            size="sm"
            onClick={(e) => {
              e.stopPropagation();
              void app.openNoteForEdit(item.id);
            }}
          >
            Edit note
          </Button>
        </>
      )}
      {item.item_kind === "lexical" && (
        <>
          <header className="capture-card__ref">
            <h3>{item.lexical_label ?? item.lexical_lemma ?? item.lexical_strong}</h3>
            <span className="capture-card__edition">Lexicon</span>
          </header>
          <p className="capture-card__text vf-mono">{item.lexical_strong}</p>
        </>
      )}
      {(item.item_kind === "person" ||
        item.item_kind === "place" ||
        item.item_kind === "event") && (
        <header className="capture-card__ref">
          <h3>{item.title ?? item.reference_entity_id}</h3>
          <span className="capture-card__edition vf-badge vf-badge--match">{item.item_kind}</span>
        </header>
      )}
      {item.item_kind !== "lexical" &&
        item.item_kind !== "note" &&
        item.item_kind !== "person" &&
        item.item_kind !== "place" &&
        item.item_kind !== "event" &&
        item.verses.map((v) => (
          <hgroup
            key={verseKey(v)}
            className={`capture-card__block ${v.text_unresolved ? "capture-card__block--unresolved" : ""}`}
          >
            <header className="capture-card__ref">
              <h3>
                {v.book_name} {v.chapter}:{v.verse}
              </h3>
              <span className="capture-card__edition">{v.edition_id}</span>
            </header>
            <p className="capture-card__text scripture-block">{v.display_text}</p>
          </hgroup>
        ))}
      {item.note && <p className="capture-card__note">{item.note}</p>}
      {item.tags.length > 0 && (
        <div className="capture-card__tags">
          {item.tags.map((t) => (
            <span key={t} className="vf-chip">
              {t}
            </span>
          ))}
        </div>
      )}
      <div className="capture-card__actions">
        {item.item_kind === "passage" && (
          <Button
            variant="ghost"
            size="sm"
            onClick={(e) => {
              e.stopPropagation();
              void app.openEditPassage(item);
            }}
          >
            Edit passage
          </Button>
        )}
        <Button
          variant="ghost"
          size="sm"
          onClick={(e) => {
            e.stopPropagation();
            void app.openCaptureInReader(item);
          }}
        >
          Open
        </Button>
        <Button
          variant="ghost"
          size="sm"
          onClick={(e) => {
            e.stopPropagation();
            app.setInspector({ type: "item", item });
          }}
        >
          Inspector
        </Button>
        <Button variant="ghost" size="sm" onClick={onMoveUp}>
          ↑
        </Button>
        <Button variant="ghost" size="sm" onClick={onMoveDown}>
          ↓
        </Button>
        <Button
          variant="ghost"
          size="sm"
          onClick={(e) => {
            e.stopPropagation();
            void app.removeItem(item.id);
          }}
        >
          Remove
        </Button>
      </div>
    </article>
  );
}