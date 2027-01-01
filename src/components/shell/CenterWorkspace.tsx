import { ChevronLeft, ChevronRight } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { verseKey } from "../../types";
import type { ReadingSettings } from "../../hooks/useReadingSettings";
import { useReadingSettings } from "../../hooks/useReadingSettings";
import { highlightLatinText } from "../../lib/highlight";
import { BookChapterPopover } from "../reader/BookChapterPopover";
import { OlScriptureReader } from "../reader/OlScriptureReader";
import { ReadingSettingsPopover } from "../reader/ReadingSettingsPopover";
import { SelectionToolbar } from "../reader/SelectionToolbar";
import { Button, Input, Select } from "../ui";
import type { AnnotationOperationApi } from "../../hooks/useAnnotationOperation";
import { AboutPanel } from "./AboutPanel";
import { LexiconWorkspace } from "./LexiconWorkspace";
import { SpaceWorkspace } from "../spaces/SpaceWorkspace";
import { HighlightsWorkspace } from "./HighlightsWorkspace";
import { KnowledgeWorkspace } from "./KnowledgeWorkspace";
import { BibleExplorerWorkspace } from "../explorer/BibleExplorerWorkspace";
import { PrayerJournalWorkspace } from "../prayer/PrayerJournalWorkspace";
import { AddToPrayerCardDialog } from "../prayer/AddToPrayerCardDialog";
import {
  EventProfileView,
  PersonProfileView,
  PlaceProfileView,
} from "../explorer/EntityProfileView";
import { ExplorerMapView } from "../explorer/ExplorerMapView";
import type { ExplorerSubview } from "../../types";

type App = ReturnType<typeof useVersefolioApp>;

const READING_MODES: {
  id: ReadingSettings["readingMode"];
  label: string;
  disabled?: (app: App) => boolean;
}[] = [
  { id: "translation", label: "Translation" },
  {
    id: "strongs",
    label: "Strong's",
    disabled: (a) => !a.editionStrongAvailable || a.editionId !== "LSG1910",
  },
  { id: "original", label: "Original" },
  { id: "parallel", label: "Parallel" },
  { id: "interlinear", label: "Interlinear" },
];

export function CenterWorkspace({
  app,
  annotationOp,
  researchTabs,
}: {
  app: App;
  annotationOp: AnnotationOperationApi;
  researchTabs: ResearchTabsApi;
}) {
  const { settings, setSettings } = useReadingSettings();

  const editionLabel = app.editionId === "LSG1910" ? "Louis Segond 1910" : "Berean Standard Bible";
  const highlightByVerse = useMemo(() => {
    const map = new Map<number, string>();
    for (const h of app.chapterHighlights) {
      map.set(h.verse, h.color);
    }
    return map;
  }, [app.chapterHighlights]);
  const [prayerAttachOpen, setPrayerAttachOpen] = useState(false);
  const openPrayerAttach =
    app.selectedRefs.length > 0 ? () => setPrayerAttachOpen(true) : undefined;

  return (
    <section className="workspace" aria-label="Workspace">
      <header className="workspace__toolbar">
        <div className="workspace__toolbar-title">
          {app.centerView === "search" && "Search"}
          {app.centerView === "scripture" && "Scripture"}
          {app.centerView === "space" && "Space"}
          {app.centerView === "tags" && "Tags"}
          {app.centerView === "lexicon" && "Lexicon"}
          {app.centerView === "knowledge" && "My Knowledge"}
          {app.centerView === "prayer" && "Prayer Journal"}
          {app.centerView === "highlights" && "Highlights"}
          {app.centerView === "explorer" && "Bible Explorer"}
          {app.centerView === "person" && "Person"}
          {app.centerView === "place" && "Place"}
          {app.centerView === "event" && "Event"}
          {app.centerView === "map" && "Map"}
          {app.centerView === "about" && "Library"}
        </div>

        {app.centerView === "scripture" && (
          <>
            <div className="workspace__breadcrumb" aria-label="Breadcrumb">
              <span>{app.currentBookName}</span>
              <span aria-hidden>›</span>
              <span>Chapter {app.chapter}</span>
            </div>
            <Select
              aria-label="Translation"
              value={app.editionId}
              onChange={(e) => void app.changeEdition(e.target.value)}
              style={{ width: "auto", minWidth: 140 }}
            >
              <option value="BSB">BSB (English)</option>
              <option value="LSG1910">LSG 1910 (Français)</option>
            </Select>
            <Button variant="ghost" size="icon" aria-label="Previous chapter" onClick={() => void app.stepChapter(-1)}>
              <ChevronLeft size={16} />
            </Button>
            <BookChapterPopover
              editionId={app.editionId}
              books={app.books}
              bookLabel={app.bookLabel}
              osisId={app.osisId}
              chapter={app.chapter}
              onSelect={(book, ch) => void app.navigateTo(book, ch)}
              onSelectVerse={(book, ch, verse) => void app.navigateTo(book, ch, verse)}
            />
            <Button variant="ghost" size="icon" aria-label="Next chapter" onClick={() => void app.stepChapter(1)}>
              <ChevronRight size={16} />
            </Button>
            <div className="reading-mode-toolbar" role="toolbar" aria-label="Reading mode">
              {READING_MODES.map((m) => (
                <Button
                  key={m.id}
                  variant={settings.readingMode === m.id ? "primary" : "ghost"}
                  size="sm"
                  disabled={m.disabled?.(app)}
                  onClick={() => setSettings({ ...settings, readingMode: m.id })}
                >
                  {m.label}
                </Button>
              ))}
            </div>
            <ReadingSettingsPopover
              settings={settings}
              setSettings={setSettings}
              strongsAvailable={app.editionStrongAvailable}
              editionIsLsg={app.editionId === "LSG1910"}
            />
          </>
        )}

        {app.centerView === "search" && (
          <Select
            aria-label="Translation filter"
            value={app.editionId}
            onChange={(e) => void app.changeEdition(e.target.value)}
            style={{ width: "auto" }}
          >
            <option value="BSB">BSB</option>
            <option value="LSG1910">LSG 1910</option>
          </Select>
        )}
      </header>

      <div className="workspace__body">
        {app.loading && <div className="vf-empty">Loading workspace…</div>}

        {!app.loading && app.centerView === "search" && (
          <SearchView app={app} editionLabel={editionLabel} onAddToPrayerCard={openPrayerAttach} />
        )}

        {!app.loading && app.centerView === "scripture" && (
          <>
            <OlScriptureReader
              editionId={app.editionId}
              bookTitle={app.currentBookName}
              chapter={app.chapter}
              verses={app.chapterVerses}
              olTokens={app.olChapterTokens}
              translationAnnotations={app.translationAnnotations}
              selection={app.selection}
              highlightByVerse={highlightByVerse}
              settings={settings}
              scrollToVerseKey={app.scrollToVerseKey}
              onScrollDone={() => app.setScrollToVerseKey(null)}
              onVerseClick={(v, ev) => app.onVerseClick(v, app.editionId, ev)}
              onTokenClick={app.onTokenClick}
              onAnnotatedWordClick={app.onAnnotatedWordClick}
            />
            <SelectionToolbar
              count={app.selectedRefs.length}
              label={app.selectionLabel}
              onCopy={() => void app.copySelection()}
              onClear={app.clearSelection}
              onAddToSpace={() => {
                if (app.activeSpaceId) void app.addSelectionToSpace(app.activeSpaceId);
                else app.setCreateSpaceOpen(true);
              }}
              onAddToExisting={
                app.activeSpaceId ? () => void app.openAddToExistingPassage() : undefined
              }
              onDragStart={app.startDragSelection}
              onHighlight={(color) => void app.highlightSelection(color)}
              onRemoveHighlight={() => void app.removeHighlightFromSelection()}
              onCrossReferences={
                app.selectedRefs.length === 1 ? () => app.openCrossReferences() : undefined
              }
              onAddToPrayerCard={openPrayerAttach}
            />
          </>
        )}

        {!app.loading && app.centerView === "lexicon" && (
          <LexiconWorkspace
            initialQuery={researchTabs.lexiconStateRef.current.query}
            initialSelectedStrong={researchTabs.lexiconStateRef.current.selectedStrong}
            onSessionChange={(s) => researchTabs.registerLexiconState(s)}
            onOpenOccurrence={(editionId, osisId, chapter, verse) => {
              void (async () => {
                const ed = editionId || app.editionId;
                await researchTabs.openOrActivate("scripture", {
                  scripture: { editionId: ed, osisId, chapter },
                });
                await app.navigateTo(osisId, chapter, verse, editionId || undefined);
              })();
            }}
            onAddToSpace={(strong, lemma, language, label) =>
              void app.addLexicalToSpace(strong, lemma, language, label)
            }
          />
        )}

        {!app.loading && app.centerView === "knowledge" && (
          <KnowledgeWorkspace app={app} tabs={researchTabs} />
        )}

        {!app.loading && app.centerView === "prayer" && (
          <PrayerJournalWorkspace tabs={researchTabs} />
        )}

        {!app.loading && app.centerView === "highlights" && (
          <HighlightsWorkspace app={app} tabs={researchTabs} />
        )}

        {!app.loading && app.centerView === "explorer" && (
          <ExplorerHost app={app} tabs={researchTabs} />
        )}

        {!app.loading && app.centerView === "person" && researchTabs.activeTab?.person && (
          <PersonProfileView
            entityId={researchTabs.activeTab.person.entityId}
            app={app}
            tabs={researchTabs}
          />
        )}

        {!app.loading && app.centerView === "place" && researchTabs.activeTab?.place && (
          <PlaceProfileView
            entityId={researchTabs.activeTab.place.entityId}
            app={app}
            tabs={researchTabs}
          />
        )}

        {!app.loading && app.centerView === "event" && researchTabs.activeTab?.event && (
          <EventProfileView
            entityId={researchTabs.activeTab.event.entityId}
            app={app}
            tabs={researchTabs}
          />
        )}

        {!app.loading && app.centerView === "map" && (
          <ExplorerMapView
            focusPlaceId={researchTabs.activeTab?.map?.focusPlaceId}
            tabs={researchTabs}
            app={app}
          />
        )}

        {!app.loading && app.centerView === "space" && (
          <SpaceWorkspace app={app} onNavigateVf={(uri) => void researchTabs.navigateVfUri(uri)} />
        )}

        {!app.loading && app.centerView === "tags" && (
          <div style={{ padding: 24 }}>
            {app.tags.length === 0 ? (
              <div className="vf-empty">
                <p className="vf-empty__title">No tags yet</p>
                <p>Add tags to a Space or captured passage in the inspector.</p>
              </div>
            ) : (
              app.tags.map((t) => (
                <span key={t.id} className="vf-chip">
                  {t.name}
                </span>
              ))
            )}
          </div>
        )}

        <AddToPrayerCardDialog
          open={prayerAttachOpen}
          scriptureRefs={app.selectedRefs}
          onClose={() => setPrayerAttachOpen(false)}
          onAttached={() => app.clearSelection()}
        />

        {!app.loading && app.centerView === "about" && (
          <AboutPanel
            init={app.init}
            spaces={app.spaces}
            annotationOp={annotationOp}
            onAnnotationsChanged={() =>
              void app.refreshEditionStrongAvailability({ reloadChapter: false })
            }
            onPrepareWorkspaceRestore={() => app.prepareForWorkspaceRestore()}
            onWorkspaceRestored={() => app.refreshWorkspaceAfterRestore()}
          />
        )}
      </div>
    </section>
  );
}

function ExplorerHost({ app, tabs }: { app: App; tabs: ResearchTabsApi }) {
  const [subview, setSubview] = useState<ExplorerSubview>(tabs.explorerStateRef.current.subview);
  useEffect(() => {
    tabs.registerExplorerState({ subview, query: tabs.explorerStateRef.current.query });
  }, [subview, tabs]);
  return (
    <BibleExplorerWorkspace
      app={app}
      tabs={tabs}
      subview={subview}
      onSubviewChange={(v) => {
        setSubview(v);
        tabs.openExplorerSubview(v);
      }}
    />
  );
}

function SearchView({
  app,
  editionLabel,
  onAddToPrayerCard,
}: {
  app: App;
  editionLabel: string;
  onAddToPrayerCard?: () => void;
}) {
  return (
    <>
      <div className="search-hero">
        <div className="search-hero__input-wrap">
          <Input
            ref={app.searchRef}
            className="search-hero__input"
            type="search"
            placeholder="Search words, H7225 / G26, or John 3:16"
            aria-label="Search Scripture"
            value={app.searchQuery}
            onChange={(e) => app.setSearchQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "ArrowDown") {
                e.preventDefault();
                app.setSuggestIndex((i: number) =>
                  Math.min(i + 1, app.searchSuggestions.length - 1),
                );
                return;
              }
              if (e.key === "ArrowUp") {
                e.preventDefault();
                app.setSuggestIndex((i: number) => Math.max(i - 1, 0));
                return;
              }
              if (e.key === "Enter") {
                const pick =
                  app.suggestIndex >= 0
                    ? app.searchSuggestions[app.suggestIndex]?.text
                    : app.searchQuery;
                if (pick) {
                  app.setSearchQuery(pick);
                  void app.runSearch();
                }
              }
            }}
            role="combobox"
            aria-expanded={app.searchSuggestions.length > 0}
            aria-autocomplete="list"
          />
          {app.searchSuggestions.length > 0 && (
            <ul className="search-suggestions" role="listbox">
              {app.searchSuggestions.map((s, idx) => (
                <li key={`${s.text}-${s.kind}`}>
                  <button
                    type="button"
                    className={idx === app.suggestIndex ? "is-active" : ""}
                    onClick={() => {
                      app.setSearchQuery(s.text);
                      void app.runSearch();
                    }}
                  >
                    {s.text} <span className="vf-badge vf-badge--match">{s.kind}</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
        <div className="search-meta" style={{ flexWrap: "wrap", gap: 8 }}>
          <Select
            aria-label="Testament filter"
            value={app.searchTestament}
            onChange={(e) => {
              app.setSearchTestament(e.target.value as "" | "OT" | "NT");
              if (app.lastSearchQuery) void app.runSearch();
            }}
          >
            <option value="">All testament</option>
            <option value="OT">Old Testament</option>
            <option value="NT">New Testament</option>
          </Select>
          <Select
            aria-label="Sort order"
            value={app.searchSort}
            onChange={(e) => {
              app.setSearchSort(e.target.value as "relevance" | "canonical");
              if (app.lastSearchQuery) void app.runSearch(app.searchOffset);
            }}
          >
            <option value="relevance">Relevance</option>
            <option value="canonical">Canonical</option>
          </Select>
          <Button variant="primary" onClick={() => void app.runSearch()} disabled={app.searching}>
            {app.searching ? "Searching…" : "Search"}
          </Button>
          <span>{editionLabel}</span>
          {app.lastSearchQuery && (
            <span>
              {app.searchTotal} result{app.searchTotal === 1 ? "" : "s"} for “{app.lastSearchQuery}”
            </span>
          )}
        </div>
        {app.searchHistory.length > 0 && (
          <div className="search-history">
            {app.searchHistory.map((h) => (
              <button key={h} type="button" className="vf-chip" onClick={() => {
                app.setSearchQuery(h);
                void app.runSearch();
              }}>
                {h}
              </button>
            ))}
            <Button variant="ghost" size="sm" onClick={app.clearSearchHistory}>
              Clear history
            </Button>
          </div>
        )}
      </div>
      {app.searchLexical && app.strongSearchResults.length > 0 ? (
        <ul className="search-results" style={{ listStyle: "none", margin: 0, padding: 0 }}>
          {app.strongSearchResults.map((hit) => (
            <li key={hit.token_key} className="search-result">
              <button
                type="button"
                className="vf-btn vf-btn--ghost vf-btn--sm"
                onClick={() => void app.openStrongHit(hit)}
              >
                <strong>
                  {hit.osis_id} {hit.chapter}:{hit.verse}
                </strong>
              </button>
              <span className="vf-badge vf-badge--match">{hit.edition_id}</span>
              <p
                className="scripture-block verse-line__text"
                style={{ margin: "4px 0 0" }}
                dir={hit.language === "heb" || hit.language === "arc" ? "rtl" : "ltr"}
              >
                {hit.surface_text}
                {hit.gloss_en ? ` — ${hit.gloss_en}` : ""}
              </p>
            </li>
          ))}
        </ul>
      ) : null}
      {app.lastSearchQuery && app.searchResults.length === 0 && !app.searchLexical && !app.searching ? (
        <div className="vf-empty">
          <p className="vf-empty__title">Search the library</p>
          <p>Try John 3:16, 2 Rois 6:15-17, &quot;ne crains point&quot;, or foi AND amour.</p>
          {app.noResultSuggestions.length > 0 && (
            <div style={{ marginTop: 12 }}>
              <p>Suggestions:</p>
              {app.noResultSuggestions.map((s) => (
                <button
                  key={s.text}
                  type="button"
                  className="vf-chip"
                  onClick={() => {
                    app.setSearchQuery(s.text);
                    void app.runSearch();
                  }}
                >
                  {s.text}
                </button>
              ))}
            </div>
          )}
        </div>
      ) : app.searchResults.length > 0 ? (
        <ul className="search-results" style={{ listStyle: "none", margin: 0, padding: 0 }}>
          {app.searchResults.map((hit) => {
            const key = verseKey(hit);
            const selected = app.selection.has(key);
            return (
              <li
                key={key}
                className={`search-result ${selected ? "search-result--selected" : ""}`}
              >
                <button
                  type="button"
                  className="verse-line__num"
                  aria-pressed={selected}
                  onClick={(e) => app.onVerseClick(hit, hit.edition_id, e, app.searchResults)}
                >
                  {hit.chapter}:{hit.verse}
                </button>
                <div>
                  <div style={{ display: "flex", gap: 8, alignItems: "center", marginBottom: 4 }}>
                    <button
                      type="button"
                      className="vf-btn vf-btn--ghost vf-btn--sm"
                      style={{ padding: 0, border: "none" }}
                      onClick={() => void app.openHit(hit)}
                    >
                      <strong>
                        {hit.book_name} {hit.chapter}:{hit.verse}
                      </strong>
                    </button>
                    <span className="vf-badge vf-badge--match">{hit.match_mode}</span>
                  </div>
                  <p className="scripture-block verse-line__text" style={{ margin: 0 }}>
                    {highlightLatinText(hit.display_text, app.lastSearchQuery)}
                  </p>
                </div>
              </li>
            );
          })}
        </ul>
      ) : null}
      {app.searchTotal > app.searchResults.length + app.searchOffset && (
        <div style={{ textAlign: "center", padding: 16 }}>
          <Button variant="ghost" onClick={() => void app.runSearch(app.searchOffset + 50)}>
            Load more results
          </Button>
        </div>
      )}
      <SelectionToolbar
        count={app.selectedRefs.length}
        label={app.selectionLabel}
        onCopy={() => void app.copySelection()}
        onClear={app.clearSelection}
        onAddToSpace={() => {
          if (app.activeSpaceId) void app.addSelectionToSpace(app.activeSpaceId);
          else app.setCreateSpaceOpen(true);
        }}
        onAddToExisting={
          app.activeSpaceId ? () => void app.openAddToExistingPassage() : undefined
        }
        onDragStart={app.startDragSelection}
        onHighlight={(color) => void app.highlightSelection(color)}
        onRemoveHighlight={() => void app.removeHighlightFromSelection()}
        onCrossReferences={
          app.selectedRefs.length === 1 ? () => app.openCrossReferences() : undefined
        }
        onAddToPrayerCard={onAddToPrayerCard}
      />
    </>
  );
}
