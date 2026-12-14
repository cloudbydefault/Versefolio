import { useState } from "react";
import { FileText, Plus } from "lucide-react";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { Button, Input } from "../ui";
import { passagesMergeCompatible } from "../../lib/passageVerses";
import { BulkTagDialog } from "./BulkTagDialog";
import { MarkdownNoteEditor } from "./MarkdownNoteEditor";
import { SpaceItemList } from "./SpaceItemList";

type App = ReturnType<typeof useVersefolioApp>;

export function SpaceWorkspace({
  app,
  onNavigateVf,
}: {
  app: App;
  onNavigateVf?: (uri: string) => void;
}) {
  const [bulkTagOpen, setBulkTagOpen] = useState(false);
  const space = app.spaces.find((s) => s.id === app.activeSpaceId);
  const childSpaces = app.spaces.filter((s) => s.parent_id === space?.id);
  const selectedPassages = app.spaceItems.filter(
    (i) => app.selectedItemIds.includes(i.id) && i.item_kind === "passage",
  );
  const canMergePassages = passagesMergeCompatible(selectedPassages);

  const filteredItems = app.spaceItems.filter((item) => {
    if (app.spaceItemFilter === "all") return true;
    if (app.spaceItemFilter === "passage") {
      return (
        item.item_kind !== "lexical" &&
        item.item_kind !== "note" &&
        item.item_kind !== "person" &&
        item.item_kind !== "place" &&
        item.item_kind !== "event"
      );
    }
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
      <div className="note-editor-shell">
      <MarkdownNoteEditor
        item={editing}
        breadcrumb={app.spaceBreadcrumb}
        onSave={app.saveNote}
        onDone={() => app.setEditingNoteId(null)}
        registerSaveHandlers={app.registerNoteSaveHandlers}
        selectedRefs={app.selectedRefs}
        onAttachVerseRefs={(refs) => void app.attachVerseRefsToNote(editing.id, refs)}
        onNavigateVf={onNavigateVf}
      />
      </div>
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
          <Button variant="ghost" size="sm" onClick={() => app.openCreateSubSpace(space)}>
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

      {app.selectedItemIds.length > 0 && (
        <div className="space-bulk-bar" role="toolbar" aria-label="Selected items">
          <span>{app.selectedItemIds.length} selected</span>
          <Button variant="ghost" size="sm" onClick={() => setBulkTagOpen(true)}>
            Tag
          </Button>
          {canMergePassages && (
            <Button variant="ghost" size="sm" onClick={() => app.openMergePassagesDialog()}>
              Merge passages
            </Button>
          )}
          <Button variant="ghost" size="sm" onClick={() => void app.bulkRemoveSelected()}>
            Remove
          </Button>
          <Button variant="ghost" size="sm" onClick={() => app.setSelectedItemIds([])}>
            Clear
          </Button>
        </div>
      )}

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

      <SpaceItemList
        app={app}
        spaceId={space.id}
        items={app.spaceItems}
        displayItems={filteredItems}
      />

      {bulkTagOpen && (
        <BulkTagDialog
          count={app.selectedItemIds.length}
          onClose={() => setBulkTagOpen(false)}
          onApply={async (tags) => {
            await app.bulkTagSelected(tags);
            setBulkTagOpen(false);
          }}
        />
      )}
    </div>
  );
}