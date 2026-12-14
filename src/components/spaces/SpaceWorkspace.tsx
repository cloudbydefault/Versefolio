import { FileText, GripVertical, Plus } from "lucide-react";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { readDndPayload, writeDndPayload } from "../../lib/dndPayload";
import { renderMarkdownPreview } from "../../lib/markdownPreview";
import { verseKey } from "../../types";
import { Button, Input } from "../ui";
import { MarkdownNoteEditor } from "./MarkdownNoteEditor";

type App = ReturnType<typeof useVersefolioApp>;

export function SpaceWorkspace({ app }: { app: App }) {
  const space = app.spaces.find((s) => s.id === app.activeSpaceId);
  const childSpaces = app.spaces.filter((s) => s.parent_id === space?.id);

  const filteredItems = app.spaceItems.filter((item) => {
    if (app.spaceItemFilter === "all") return true;
    if (app.spaceItemFilter === "passage") return item.item_kind !== "lexical" && item.item_kind !== "note";
    return item.item_kind === app.spaceItemFilter;
  });

  const editing = app.spaceItems.find((i) => i.id === app.editingNoteId && i.item_kind === "note");

  if (!space) {
    return (
      <div className="vf-empty">
        <p className="vf-empty__title">Select a Space</p>
        <p>Choose a Space in the sidebar to review your research collection.</p>
      </div>
    );
  }

  if (editing) {
    return (
      <MarkdownNoteEditor
        item={editing}
        onSave={app.saveNote}
        onDone={() => app.setEditingNoteId(null)}
      />
    );
  }

  return (
    <div className="space-workspace">
      <nav className="space-workspace__crumb" aria-label="Breadcrumb">
        {app.spaceBreadcrumb.map((s, i) => (
          <span key={s.id}>
            {i > 0 && " › "}
            <button type="button" className="vf-link" onClick={() => void app.selectSpace(s.id)}>
              {s.name}
            </button>
          </span>
        ))}
      </nav>
      <header className="space-workspace__header">
        <div>
          <h2>{space.name}</h2>
          {space.description && <p className="space-workspace__desc">{space.description}</p>}
        </div>
        <div className="space-workspace__actions">
          <Button variant="ghost" size="sm" onClick={() => void app.createNote("New note")}>
            <FileText size={14} /> Add note
          </Button>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              const name = window.prompt("Sub-Space name");
              if (name?.trim()) void app.createChildSpace(space.id, name.trim());
            }}
          >
            <Plus size={14} /> Sub-Space
          </Button>
        </div>
      </header>

      {childSpaces.length > 0 && (
        <section className="space-workspace__children">
          {childSpaces.map((c) => (
            <button key={c.id} type="button" className="vf-chip" onClick={() => void app.selectSpace(c.id)}>
              {c.name} ({c.item_count})
            </button>
          ))}
        </section>
      )}

      <section className="space-workspace__toolbar">
        <div className="space-workspace__filters" role="tablist">
          {(["all", "passage", "lexical", "note"] as const).map((f) => (
            <Button
              key={f}
              size="sm"
              variant={app.spaceItemFilter === f ? "primary" : "ghost"}
              onClick={() => app.setSpaceItemFilter(f)}
            >
              {f === "all" ? "All" : f === "passage" ? "Passages" : f === "lexical" ? "Word studies" : "Notes"}
            </Button>
          ))}
        </div>
        <Input
          type="search"
          placeholder="Search this Space…"
          value={app.spaceSearchQuery}
          onChange={(e) => void app.runSpaceSearch(e.target.value)}
          aria-label="Search within Space"
          style={{ maxWidth: 280 }}
        />
      </section>

      {app.spaceSearchHits.length > 0 && (
        <ul className="space-search-hits">
          {app.spaceSearchHits.map((h) => (
            <li key={`${h.item_id}-${h.title}`}>
              <strong>{h.title}</strong>
              <span className="vf-badge">{h.space_name}</span>
              <p>{h.snippet}</p>
            </li>
          ))}
        </ul>
      )}

      <section
        className="capture-list space-workspace__drops"
        onDragOver={(e) => {
          e.preventDefault();
          app.setDragOverSpaceId(space.id);
        }}
        onDragLeave={() => app.setDragOverSpaceId(null)}
        onDrop={(e) => {
          e.preventDefault();
          const payload = readDndPayload(e.dataTransfer);
          if (payload?.kind === "verses") void app.onDropVersesPayload(space.id, payload.refs);
          app.setDragOverSpaceId(null);
        }}
      >
        {filteredItems.length === 0 ? (
          <div className="vf-empty vf-empty--drop">
            <p className="vf-empty__title">No items yet</p>
            <p>Drag verses, lexicon entries, or notes here — or use Add to Space while reading.</p>
          </div>
        ) : (
          filteredItems.map((item) => (
            <article
              key={item.id}
              className={`capture-card ${app.selectedItemIds.includes(item.id) ? "capture-card--selected" : ""}`}
              draggable
              onDragStart={(e) => {
                const ids =
                  app.selectedItemIds.length > 0 && app.selectedItemIds.includes(item.id)
                    ? app.selectedItemIds
                    : [item.id];
                writeDndPayload(
                  e.dataTransfer,
                  { kind: "space_items", itemIds: ids, mode: e.altKey ? "copy" : "move" },
                  `${ids.length} item${ids.length === 1 ? "" : "s"}${e.altKey ? " (copy)" : ""}`,
                );
              }}
              onClick={(ev) => {
                if (ev.metaKey || ev.ctrlKey) {
                  setToggle(app, item.id);
                } else {
                  app.setSelectedItemIds([item.id]);
                }
              }}
            >
              <GripVertical size={14} className="capture-card__handle" aria-hidden />
              {item.item_kind === "note" && (
                <>
                  <h3>{item.title ?? "Untitled note"}</h3>
                  <div
                    className="capture-card__note-preview"
                    dangerouslySetInnerHTML={{
                      __html: renderMarkdownPreview((item.body_markdown ?? "").slice(0, 400)),
                    }}
                  />
                  <Button variant="ghost" size="sm" onClick={() => app.setEditingNoteId(item.id)}>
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
              {item.item_kind !== "lexical" && item.item_kind !== "note" &&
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
                <Button variant="ghost" size="sm" onClick={() => void app.openCaptureInReader(item)}>
                  Open
                </Button>
                <Button variant="ghost" size="sm" onClick={() => app.setInspector({ type: "item", item })}>
                  Inspector
                </Button>
                <Button variant="ghost" size="sm" onClick={() => void app.removeItem(item.id)}>
                  Remove
                </Button>
              </div>
            </article>
          ))
        )}
      </section>
    </div>
  );
}

function setToggle(app: App, id: string) {
  app.setSelectedItemIds((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
}