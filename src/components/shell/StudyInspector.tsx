import { PanelRightClose } from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import type { SpaceItemDetail, SpaceSummary } from "../../types";
import { verseKey } from "../../types";
import { Button, Input, Label, Textarea } from "../ui";

type App = ReturnType<typeof useVersefolioApp>;

export function StudyInspector({
  app,
  onCollapse,
}: {
  app: App;
  onCollapse: () => void;
}) {
  const inspectorSpace = app.spaces.find(
    (s) => app.inspector.type === "space" && s.id === app.inspector.spaceId,
  );

  return (
    <aside className="inspector-pane" aria-label="Study inspector">
      <header className="inspector-pane__header">
        <span>Inspector</span>
        <Button variant="ghost" size="icon" aria-label="Collapse inspector" onClick={onCollapse}>
          <PanelRightClose size={16} />
        </Button>
      </header>
      <div className="inspector-pane__body">
        {app.inspector.type === "selection" && app.selectedRefs.length > 0 && (
          <SelectionInspector app={app} />
        )}

        {app.inspector.type === "space" && inspectorSpace && (
          <SpaceInspectorPanel
            space={inspectorSpace}
            tags={app.spaceTags}
            onSave={async (name, note, tagsCsv) => {
              const spaceId =
                app.inspector.type === "space" ? app.inspector.spaceId : "";
              await api.spacesUpdate(spaceId, name, note);
              await api.spacesSetTags(
                spaceId,
                tagsCsv
                  .split(",")
                  .map((t) => t.trim())
                  .filter(Boolean),
              );
              await app.refreshSpaces();
              app.setTags(await api.tagsList());
            }}
          />
        )}

        {app.inspector.type === "item" && (
          <ItemInspectorPanel
            item={app.inspector.item}
            onSave={async (note, tagsCsv) => {
              const item = app.inspector.type === "item" ? app.inspector.item : null;
              if (!item) return;
              await api.spacesUpdateItemNote(item.id, note || null);
              await api.itemSetTags(
                item.id,
                tagsCsv
                  .split(",")
                  .map((t) => t.trim())
                  .filter(Boolean),
              );
              await app.refreshSpaces();
              app.setTags(await api.tagsList());
            }}
          />
        )}

        {app.inspector.type === "none" && (
          <div className="vf-empty" style={{ padding: "24px 0" }}>
            <p className="vf-empty__title">Nothing selected</p>
            <p>Select verses, a Space, or a capture to study notes and tags.</p>
          </div>
        )}

        <div
          style={{
            marginTop: 24,
            padding: 12,
            border: "1px dashed var(--color-border)",
            borderRadius: 8,
            color: "var(--color-text-secondary)",
            fontSize: 12,
          }}
          aria-disabled
        >
          <strong style={{ color: "var(--color-text)" }}>Original language (0.2)</strong>
          <p style={{ margin: "6px 0 0" }}>
            Morphology, Strong&apos;s links, and parallel originals are not available in this build.
          </p>
        </div>
      </div>
    </aside>
  );
}

function SelectionInspector({ app }: { app: App }) {
  return (
    <div>
      <Label>Selected passage</Label>
      <p style={{ margin: "4px 0 12px", fontFamily: "var(--font-scripture)" }}>{app.selectionLabel}</p>
      <ul style={{ listStyle: "none", padding: 0, margin: "0 0 16px" }}>
        {app.selectedRefs.map((r) => {
          const key = verseKey(r);
          return (
            <li key={key} style={{ marginBottom: 8, fontSize: 13, color: "var(--color-text-secondary)" }}>
              {app.selectionTexts.get(key)?.slice(0, 120)}
              {(app.selectionTexts.get(key)?.length ?? 0) > 120 ? "…" : ""}
            </li>
          );
        })}
      </ul>
      <Label>Add to Space</Label>
      <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 6 }}>
        {app.spaces.map((s) => (
          <Button key={s.id} variant="ghost" size="sm" onClick={() => void app.addSelectionToSpace(s.id)}>
            {s.name}
          </Button>
        ))}
        <Button variant="primary" size="sm" onClick={() => app.setCreateSpaceOpen(true)}>
          New Space…
        </Button>
      </div>
    </div>
  );
}

function SpaceInspectorPanel({
  space,
  tags,
  onSave,
}: {
  space: SpaceSummary;
  tags: string[];
  onSave: (name: string, note: string, tagsCsv: string) => Promise<void>;
}) {
  const [name, setName] = useState(space.name);
  const [note, setNote] = useState(space.note ?? "");
  const [tagsCsv, setTagsCsv] = useState(tags.join(", "));

  useEffect(() => {
    setName(space.name);
    setNote(space.note ?? "");
    setTagsCsv(tags.join(", "));
  }, [space, tags]);

  return (
    <FormBlock title="Space">
      <Label htmlFor="space-name">Name</Label>
      <Input id="space-name" value={name} onChange={(e) => setName(e.target.value)} />
      <Label htmlFor="space-note">Note</Label>
      <Textarea id="space-note" rows={4} value={note} onChange={(e) => setNote(e.target.value)} />
      <Label htmlFor="space-tags">Tags</Label>
      <Input
        id="space-tags"
        value={tagsCsv}
        placeholder="comma-separated"
        onChange={(e) => setTagsCsv(e.target.value)}
      />
      <Button variant="primary" style={{ marginTop: 12 }} onClick={() => onSave(name, note, tagsCsv)}>
        Save
      </Button>
    </FormBlock>
  );
}

function ItemInspectorPanel({
  item,
  onSave,
}: {
  item: SpaceItemDetail;
  onSave: (note: string, tagsCsv: string) => Promise<void>;
}) {
  const [note, setNote] = useState(item.note ?? "");
  const [tagsCsv, setTagsCsv] = useState(item.tags.join(", "));

  useEffect(() => {
    setNote(item.note ?? "");
    setTagsCsv(item.tags.join(", "));
  }, [item]);

  return (
    <FormBlock title="Capture">
      {item.verses.map((v) => (
        <p key={verseKey(v)} className="scripture-block" style={{ fontSize: 14, margin: "0 0 8px" }}>
          {v.book_name} {v.chapter}:{v.verse}
        </p>
      ))}
      <Label htmlFor="item-note">Passage note</Label>
      <Textarea id="item-note" rows={4} value={note} onChange={(e) => setNote(e.target.value)} />
      <Label htmlFor="item-tags">Tags</Label>
      <Input id="item-tags" value={tagsCsv} onChange={(e) => setTagsCsv(e.target.value)} />
      <Button variant="primary" style={{ marginTop: 12 }} onClick={() => onSave(note, tagsCsv)}>
        Save
      </Button>
    </FormBlock>
  );
}

function FormBlock({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div>
      <h3 style={{ margin: "0 0 12px", fontSize: 13, fontWeight: 600 }}>{title}</h3>
      {children}
    </div>
  );
}