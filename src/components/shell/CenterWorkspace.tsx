import {
  ChevronLeft,
  ChevronRight,
  SlidersHorizontal,
} from "lucide-react";
import { useState } from "react";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { verseKey } from "../../types";
import { useReadingSettings } from "../../hooks/useReadingSettings";
import { highlightLatinText } from "../../lib/highlight";
import { BookChapterPopover } from "../reader/BookChapterPopover";
import { OlScriptureReader } from "../reader/OlScriptureReader";
import { SelectionToolbar } from "../reader/SelectionToolbar";
import { Button, Input, Label, Select } from "../ui";
import { AboutPanel } from "./AboutPanel";
import { LexiconWorkspace } from "./LexiconWorkspace";

type App = ReturnType<typeof useVersefolioApp>;

export function CenterWorkspace({ app }: { app: App }) {
  const { settings, setSettings } = useReadingSettings();
  const [showReadingSettings, setShowReadingSettings] = useState(false);

  const editionLabel = app.editionId === "LSG1910" ? "Louis Segond 1910" : "Berean Standard Bible";

  return (
    <section className="workspace" aria-label="Workspace">
      <header className="workspace__toolbar">
        <div className="workspace__toolbar-title">
          {app.centerView === "search" && "Search"}
          {app.centerView === "scripture" && "Scripture"}
          {app.centerView === "space" && "Space"}
          {app.centerView === "tags" && "Tags"}
          {app.centerView === "lexicon" && "Lexicon"}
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
            <Button
              variant="ghost"
              size="sm"
              aria-expanded={showReadingSettings}
              onClick={() => setShowReadingSettings((v) => !v)}
            >
              <SlidersHorizontal size={14} />
              Reading
            </Button>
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

      {showReadingSettings && app.centerView === "scripture" && (
        <div className="reading-settings" style={{ margin: "12px 16px 0" }}>
          <Label>Font size ({settings.fontSize}px)</Label>
          <input
            type="range"
            min={15}
            max={24}
            value={settings.fontSize}
            onChange={(e) => setSettings({ ...settings, fontSize: Number(e.target.value) })}
          />
          <Label>Line height ({settings.lineHeight.toFixed(2)})</Label>
          <input
            type="range"
            min={150}
            max={220}
            value={settings.lineHeight * 100}
            onChange={(e) =>
              setSettings({ ...settings, lineHeight: Number(e.target.value) / 100 })
            }
          />
          <Label>Verse spacing ({settings.verseSpacing.toFixed(1)}em)</Label>
          <input
            type="range"
            min={0}
            max={12}
            value={settings.verseSpacing * 10}
            onChange={(e) =>
              setSettings({ ...settings, verseSpacing: Number(e.target.value) / 10 })
            }
          />
          <Label>Reading width ({settings.maxWidth}ch)</Label>
          <input
            type="range"
            min={52}
            max={88}
            value={settings.maxWidth}
            onChange={(e) => setSettings({ ...settings, maxWidth: Number(e.target.value) })}
          />
          <Label>Original text size ({settings.olFontSize}px)</Label>
          <input
            type="range"
            min={16}
            max={28}
            value={settings.olFontSize}
            onChange={(e) => setSettings({ ...settings, olFontSize: Number(e.target.value) })}
          />
          <Label htmlFor="reading-mode">Reading mode</Label>
          <Select
            id="reading-mode"
            aria-label="Reading mode"
            value={settings.readingMode}
            onChange={(e) =>
              setSettings({
                ...settings,
                readingMode: e.target.value as typeof settings.readingMode,
              })
            }
          >
            <option value="translation">Translation</option>
            <option value="original">Original language</option>
            <option value="parallel">Parallel</option>
            <option value="interlinear">Interlinear</option>
            <option
              value="strongs"
              disabled={!app.editionStrongAvailable || app.editionId !== "LSG1910"}
            >
              Strong&apos;s (LSG annotations)
            </option>
          </Select>
          {settings.readingMode === "strongs" && (
            <label className="vf-inline-check">
              <input
                type="checkbox"
                checked={settings.showStrongNumbers}
                onChange={(e) =>
                  setSettings({ ...settings, showStrongNumbers: e.target.checked })
                }
              />
              Show Strong numbers
            </label>
          )}
        </div>
      )}

      <div className="workspace__body">
        {app.loading && <div className="vf-empty">Loading workspace…</div>}

        {!app.loading && app.centerView === "search" && (
          <SearchView app={app} editionLabel={editionLabel} />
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
              onDragStart={app.startDragSelection}
            />
          </>
        )}

        {!app.loading && app.centerView === "lexicon" && (
          <LexiconWorkspace
            onOpenOccurrence={(_editionId, osisId, chapter, verse) => {
              void app.navigateTo(osisId, chapter, verse);
              app.setCenterView("scripture");
            }}
            onAddToSpace={(strong, lemma, language, label) =>
              void app.addLexicalToSpace(strong, lemma, language, label)
            }
          />
        )}

        {!app.loading && app.centerView === "space" && (
          <SpaceCapturesView app={app} />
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

        {!app.loading && app.centerView === "about" && (
          <AboutPanel init={app.init} onAnnotationsChanged={app.refreshEditionStrongAvailability} />
        )}
      </div>
    </section>
  );
}

function SearchView({ app, editionLabel }: { app: App; editionLabel: string }) {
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
        onDragStart={app.startDragSelection}
      />
    </>
  );
}

function SpaceCapturesView({ app }: { app: App }) {
  const space = app.spaces.find((s) => s.id === app.activeSpaceId);
  if (!space) {
    return (
      <div className="vf-empty">
        <p className="vf-empty__title">Select a Space</p>
        <p>Choose a Space in the sidebar to review captured passages.</p>
      </div>
    );
  }
  return (
    <div className="capture-list">
      <h2 style={{ margin: "0 0 4px", fontSize: 18 }}>{space.name}</h2>
      <p style={{ margin: "0 0 16px", color: "var(--color-text-secondary)" }}>
        {space.item_count} capture{space.item_count === 1 ? "" : "s"}
      </p>
      {app.spaceItems.length === 0 ? (
        <div className="vf-empty">
          <p className="vf-empty__title">No passages yet</p>
          <p>Drag verses from search or scripture onto “{space.name}” in the sidebar, or use Add to Space.</p>
        </div>
      ) : (
        app.spaceItems.map((item) => (
          <article key={item.id} className="capture-card">
            {item.item_kind === "lexical" && (
              <hgroup className="capture-card__block">
                <header className="capture-card__ref">
                  <h3>{item.lexical_label ?? item.lexical_lemma ?? item.lexical_strong}</h3>
                  <span className="capture-card__edition">Lexicon</span>
                </header>
                <p className="capture-card__text vf-mono">{item.lexical_strong}</p>
              </hgroup>
            )}
            {item.item_kind !== "lexical" &&
            item.verses.map((v) => (
              <hgroup
                key={verseKey(v)}
                className={`capture-card__block ${v.text_unresolved ? "capture-card__block--unresolved" : ""}`}
              >
                <header className="capture-card__ref">
                  <h3>
                    {v.book_name} {v.chapter}:{v.verse}
                  </h3>
                  <span className="capture-card__edition">
                    {v.edition_id === "LSG1910" ? "LSG 1910" : "BSB"}
                  </span>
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
                Open in reader
              </Button>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => app.setInspector({ type: "item", item })}
              >
                Inspector
              </Button>
              <Button variant="ghost" size="sm" onClick={() => void app.removeItem(item.id)}>
                Remove
              </Button>
            </div>
          </article>
        ))
      )}
    </div>
  );
}