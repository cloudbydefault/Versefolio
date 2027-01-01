import { PanelRightClose } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api } from "../../api/client";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import type { OlToken, RelatedStudyItem, SpaceItemDetail, SpaceSummary } from "../../types";
import { verseKey } from "../../types";
import { TagChipEditor } from "../ui/TagChipEditor";
import { Button, Input, Label, Textarea } from "../ui";
import { RelatedStudiesPanel } from "./RelatedStudiesPanel";
import { CrossReferencesPanel } from "../explorer/CrossReferencesPanel";
import { ReferenceEntitiesPanel } from "../explorer/ReferenceEntitiesPanel";

type App = ReturnType<typeof useVersefolioApp>;

export function StudyInspector({
  app,
  researchTabs,
  onCollapse,
}: {
  app: App;
  researchTabs: ResearchTabsApi;
  onCollapse: () => void;
}) {
  const inspectorSpace = app.spaces.find(
    (s) => app.inspector.type === "space" && s.id === app.inspector.spaceId,
  );

  const openRelated = useCallback(
    async (item: RelatedStudyItem) => {
      if (item.deleted) return;
      if (item.space_id) {
        await researchTabs.openSpaceTab(item.space_id);
        if (item.item_id) {
          const rows = await api.spacesItems(item.space_id);
          const row = rows.find((i) => i.id === item.item_id);
          if (row?.item_kind === "note") {
            await app.openNoteForEdit(row.id);
          } else if (row) {
            app.setInspector({ type: "item", item: row });
          }
        }
        return;
      }
      if (item.edition_id && item.osis_id && item.chapter != null && item.verse != null) {
        await researchTabs.openOrActivate("scripture", {
          scripture: {
            editionId: item.edition_id,
            osisId: item.osis_id,
            chapter: item.chapter,
          },
        });
        await app.navigateTo(item.osis_id, item.chapter, item.verse, item.edition_id);
      }
    },
    [app, researchTabs],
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
          <SelectionInspector app={app} researchTabs={researchTabs} openRelated={openRelated} />
        )}

        {app.inspector.type === "space" && inspectorSpace && (
          <SpaceInspectorPanel
            space={inspectorSpace}
            tags={app.spaceTags}
            allTags={app.tags.map((t) => t.name)}
            onSave={async (name, note, tagList) => {
              const spaceId =
                app.inspector.type === "space" ? app.inspector.spaceId : "";
              await api.spacesUpdate(spaceId, name, note);
              await api.spacesSetTags(spaceId, tagList);
              await app.refreshSpaces();
              app.setTags(await api.tagsList());
            }}
          />
        )}

        {app.inspector.type === "token" && (
          <TokenInspectorPanel token={app.inspector.token} app={app} openRelated={openRelated} />
        )}

        {app.inspector.type === "item" && (
          <ItemInspectorPanel
            item={app.inspector.item}
            allTags={app.tags.map((t) => t.name)}
            openRelated={openRelated}
            onSave={async (note, tagList) => {
              const item = app.inspector.type === "item" ? app.inspector.item : null;
              if (!item) return;
              await api.spacesUpdateItemNote(item.id, note || null);
              await api.itemSetTags(item.id, tagList);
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
          <strong style={{ color: "var(--color-text)" }}>Lexical study</strong>
          <p style={{ margin: "6px 0 0" }}>
            Open the <strong>Lexicon</strong> sidebar for Strong&apos;s lookup and occurrences. Token-level
            morphology in the inspector follows in a patch.
          </p>
        </div>
      </div>
    </aside>
  );
}

function SelectionInspector({
  app,
  researchTabs,
  openRelated,
}: {
  app: App;
  researchTabs: ResearchTabsApi;
  openRelated: (item: RelatedStudyItem) => void;
}) {
  const first = app.selectedRefs[0];
  const loadRelated = useCallback(async () => {
    if (!first) return [];
    return api.relatedStudiesVerse(first.edition_id, first.osis_id, first.chapter, first.verse);
  }, [first]);

  return (
    <div>
      <Label>Selected passage</Label>
      <p style={{ margin: "4px 0 12px", fontFamily: "var(--font-scripture)" }}>{app.selectionLabel}</p>
      <p className="vf-muted vf-small" style={{ margin: "0 0 12px" }}>
        Cross-references for the first selected verse are listed below. Use{" "}
        <strong>Cross-references</strong> on the selection toolbar to jump here.
      </p>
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
      {first && (
        <>
          <CrossReferencesPanel
            verse={first}
            editionId={first.edition_id}
            onOpenVerse={(osisId, chapter, verse) =>
              void (async () => {
                await researchTabs.openOrActivate("scripture", {
                  scripture: {
                    editionId: first.edition_id,
                    osisId,
                    chapter,
                  },
                });
                await app.navigateTo(osisId, chapter, verse, first.edition_id);
              })()
            }
          />
          <ReferenceEntitiesPanel
            verse={first}
            entityKind="person"
            title="People"
            onOpenEntity={(_kind, id, label) => void researchTabs.openPersonTab(id, label)}
          />
          <ReferenceEntitiesPanel
            verse={first}
            entityKind="place"
            title="Places"
            onOpenEntity={(_kind, id, label) => void researchTabs.openPlaceTab(id, label)}
          />
          <RelatedStudiesPanel title="Related studies" load={loadRelated} onOpen={openRelated} />
        </>
      )}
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
  allTags,
  onSave,
}: {
  space: SpaceSummary;
  tags: string[];
  allTags: string[];
  onSave: (name: string, note: string, tagList: string[]) => Promise<void>;
}) {
  const [name, setName] = useState(space.name);
  const [note, setNote] = useState(space.note ?? "");
  const [tagList, setTagList] = useState(tags);
  const dirty =
    name !== space.name ||
    note !== (space.note ?? "") ||
    tagList.join("\0") !== tags.join("\0");

  useEffect(() => {
    setName(space.name);
    setNote(space.note ?? "");
    setTagList(tags);
  }, [space, tags]);

  return (
    <FormBlock title="Space">
      <Label htmlFor="space-name">Name</Label>
      <Input id="space-name" value={name} onChange={(e) => setName(e.target.value)} />
      <Label htmlFor="space-note">Note</Label>
      <Textarea id="space-note" rows={4} value={note} onChange={(e) => setNote(e.target.value)} />
      <Label>Tags</Label>
      <TagChipEditor value={tagList} suggestions={allTags} onChange={setTagList} />
      <Button
        variant="primary"
        style={{ marginTop: 12 }}
        disabled={!dirty}
        onClick={() => onSave(name, note, tagList)}
      >
        {dirty ? "Save changes" : "Saved"}
      </Button>
    </FormBlock>
  );
}

function TokenInspectorPanel({
  token,
  app,
  openRelated,
}: {
  token: OlToken;
  app: App;
  openRelated: (item: RelatedStudyItem) => void;
}) {
  const [entry, setEntry] = useState<Awaited<ReturnType<typeof api.lexiconLookup>>>(null);
  const [morph, setMorph] = useState<string | null>(null);
  const strong = token.strong_extended || token.strong_classical;

  const loadRelated = useCallback(async () => {
    if (!strong) return [];
    return api.relatedStudiesStrong(strong);
  }, [strong]);

  useEffect(() => {
    void (async () => {
      if (token.strong_extended) {
        setEntry(await api.lexiconLookup(token.strong_extended));
      } else {
        setEntry(null);
      }
      if (token.morphology) {
        const lang = token.language === "heb" || token.language === "arc" ? "heb" : "grc";
        setMorph(await api.morphologyExpansion(token.morphology, lang));
      } else {
        setMorph(null);
      }
    })();
  }, [token]);

  return (
    <FormBlock title="Word study">
      <p
        className="scripture-block"
        dir={token.language === "heb" || token.language === "arc" ? "rtl" : "ltr"}
        style={{ fontSize: 20 }}
      >
        {token.surface_text}
      </p>
      {token.transliteration && <p className="vf-muted">{token.transliteration}</p>}
      {token.strong_extended && <p className="vf-mono">{token.strong_extended}</p>}
      {token.gloss_en && <p>{token.gloss_en}</p>}
      {token.morphology && (
        <p>
          <span className="vf-mono">{token.morphology}</span>
          {morph ? ` — ${morph}` : null}
        </p>
      )}
      {token.alignment_status && (
        <p className="vf-muted" style={{ fontSize: "0.85rem" }}>
          Alignment: {token.alignment_status}
          {token.alignment_source_key ? ` ← ${token.alignment_source_key}` : ""}
        </p>
      )}
      {entry && (
        <p dangerouslySetInnerHTML={{ __html: entry.gloss_brief || entry.definition.slice(0, 280) }} />
      )}
      {strong && (
        <RelatedStudiesPanel title="Related studies" load={loadRelated} onOpen={openRelated} />
      )}
      <Button
        variant="ghost"
        size="sm"
        onClick={() =>
          void app.addLexicalToSpace(
            token.strong_extended || token.surface_text,
            entry?.lemma,
            token.language,
            token.surface_text,
          )
        }
      >
        Add to Space
      </Button>
    </FormBlock>
  );
}

function ItemInspectorPanel({
  item,
  allTags,
  openRelated,
  onSave,
}: {
  item: SpaceItemDetail;
  allTags: string[];
  openRelated: (item: RelatedStudyItem) => void;
  onSave: (note: string, tagList: string[]) => Promise<void>;
}) {
  const [note, setNote] = useState(item.note ?? "");
  const [tagList, setTagList] = useState(item.tags);
  const dirty = note !== (item.note ?? "") || tagList.join("\0") !== item.tags.join("\0");

  const loadBacklinks = useCallback(async () => {
    if (item.item_kind !== "note") return [];
    return api.backlinksForNote(item.id);
  }, [item.id, item.item_kind]);

  useEffect(() => {
    setNote(item.note ?? "");
    setTagList(item.tags);
  }, [item]);

  return (
    <FormBlock title="Capture">
      {item.item_kind === "lexical" && (
        <p className="vf-mono">{item.lexical_strong}</p>
      )}
      {(item.item_kind === "person" ||
        item.item_kind === "place" ||
        item.item_kind === "event") && (
        <p>
          <span className="vf-badge vf-badge--match">{item.item_kind}</span>{" "}
          {item.title ?? item.reference_entity_id}
        </p>
      )}
      {item.verses.map((v) => (
        <header key={verseKey(v)} className="capture-card__ref" style={{ marginBottom: 8 }}>
          <strong>
            {v.book_name} {v.chapter}:{v.verse}
          </strong>
        </header>
      ))}
      <Label htmlFor="item-note">Passage note</Label>
      <Textarea id="item-note" rows={4} value={note} onChange={(e) => setNote(e.target.value)} />
      <Label>Tags</Label>
      <TagChipEditor value={tagList} suggestions={allTags} onChange={setTagList} />
      <Button
        variant="primary"
        style={{ marginTop: 12 }}
        disabled={!dirty}
        onClick={() => onSave(note, tagList)}
      >
        {dirty ? "Save changes" : "Saved"}
      </Button>
      {item.item_kind === "note" && (
        <RelatedStudiesPanel title="Backlinks" load={loadBacklinks} onOpen={openRelated} />
      )}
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