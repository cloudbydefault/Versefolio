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
import { ScriptureReader } from "../reader/ScriptureReader";
import { SelectionToolbar } from "../reader/SelectionToolbar";
import { Button, Input, Label, Select } from "../ui";
import { AboutPanel } from "./AboutPanel";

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
            <Select
              aria-label="Book"
              value={app.osisId}
              onChange={(e) => void app.changeBook(e.target.value)}
              style={{ width: "auto", minWidth: 120 }}
            >
              {app.books.map((b) => (
                <option key={b.osis_id} value={b.osis_id}>
                  {app.bookLabel(b)}
                </option>
              ))}
            </Select>
            <Input
              type="number"
              aria-label="Chapter number"
              min={1}
              value={app.chapter}
              onChange={(e) => void app.changeChapter(Number(e.target.value) || 1)}
              style={{ width: 64 }}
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
            min={36}
            max={72}
            value={settings.maxWidth}
            onChange={(e) => setSettings({ ...settings, maxWidth: Number(e.target.value) })}
          />
        </div>
      )}

      <div className="workspace__body">
        {app.loading && <div className="vf-empty">Loading workspace…</div>}

        {!app.loading && app.centerView === "search" && (
          <SearchView app={app} editionLabel={editionLabel} />
        )}

        {!app.loading && app.centerView === "scripture" && (
          <>
            <ScriptureReader
              editionId={app.editionId}
              bookTitle={app.currentBookName}
              chapter={app.chapter}
              verses={app.chapterVerses}
              selection={app.selection}
              settings={settings}
              onVerseClick={(v, ev) => app.onVerseClick(v, app.editionId, ev)}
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

        {!app.loading && app.centerView === "about" && <AboutPanel init={app.init} />}
      </div>
    </section>
  );
}

function SearchView({ app, editionLabel }: { app: App; editionLabel: string }) {
  return (
    <>
      <div className="search-hero">
        <Input
          ref={app.searchRef}
          className="search-hero__input"
          type="search"
          placeholder="Search words or type a reference — John 3:16, loved"
          aria-label="Search Scripture"
          value={app.searchQuery}
          onChange={(e) => app.setSearchQuery(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && void app.runSearch()}
        />
        <div className="search-meta">
          <Button variant="primary" onClick={() => void app.runSearch()} disabled={app.searching}>
            {app.searching ? "Searching…" : "Search"}
          </Button>
          <span>{editionLabel}</span>
          {app.searchResults.length > 0 && app.lastSearchQuery && (
            <span>
              {app.searchResults.length} result{app.searchResults.length === 1 ? "" : "s"} for “
              {app.lastSearchQuery}”
            </span>
          )}
        </div>
        <div className="search-filters-placeholder" aria-hidden="false">
          Suggestions, testament filters, and edition-wide search ship in milestone 0.1B.
        </div>
      </div>
      {app.searchResults.length === 0 ? (
        <div className="vf-empty">
          <p className="vf-empty__title">Search the demo corpus</p>
          <p>Try a reference like John 3:16 or a prefix like “lov”.</p>
        </div>
      ) : (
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
            {item.verses.map((v) => (
              <p key={verseKey(v)} className="scripture-block" style={{ margin: "0 0 8px" }}>
                <strong>
                  {v.book_name} {v.chapter}:{v.verse}
                </strong>{" "}
                {v.display_text}
              </p>
            ))}
            <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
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