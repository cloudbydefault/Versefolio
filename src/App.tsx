import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Panel,
  PanelGroup,
  PanelResizeHandle,
} from "react-resizable-panels";
import { api } from "./api/client";
import {
  formatRefList,
  refsFromSelection,
  selectRange,
  toggleInSet,
} from "./lib/selection";
import type {
  AppInitStatus,
  BookInfo,
  NavSection,
  SearchHit,
  SpaceItemDetail,
  SpaceSummary,
  TagInfo,
  ThemeMode,
  VerseDetail,
} from "./types";
import { DND_MIME, verseKey } from "./types";
import "./styles/app.css";

type ToastState =
  | { kind: "message"; text: string }
  | { kind: "undo"; text: string; item: SpaceItemDetail }
  | null;

type InspectorTarget =
  | { type: "space"; spaceId: string }
  | { type: "item"; item: SpaceItemDetail }
  | { type: "none" };

function useTheme() {
  const [theme, setTheme] = useState<ThemeMode>(() => {
    return (localStorage.getItem("vf-theme") as ThemeMode) || "system";
  });

  useEffect(() => {
    localStorage.setItem("vf-theme", theme);
    const root = document.documentElement;
    const resolved =
      theme === "system"
        ? window.matchMedia("(prefers-color-scheme: dark)").matches
          ? "dark"
          : "light"
        : theme;
    root.setAttribute("data-theme", resolved);
  }, [theme]);

  return { theme, setTheme };
}

export default function App() {
  const searchRef = useRef<HTMLInputElement>(null);
  const { theme, setTheme } = useTheme();

  const [init, setInit] = useState<AppInitStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [nav, setNav] = useState<NavSection>("search");
  const [editionId, setEditionId] = useState("BSB");
  const [books, setBooks] = useState<BookInfo[]>([]);
  const [osisId, setOsisId] = useState("John");
  const [chapter, setChapter] = useState(3);
  const [chapterVerses, setChapterVerses] = useState<VerseDetail[]>([]);

  const [searchQuery, setSearchQuery] = useState("");
  const [searchResults, setSearchResults] = useState<SearchHit[]>([]);
  const [searching, setSearching] = useState(false);

  const [spaces, setSpaces] = useState<SpaceSummary[]>([]);
  const [activeSpaceId, setActiveSpaceId] = useState<string | null>(null);
  const [spaceItems, setSpaceItems] = useState<SpaceItemDetail[]>([]);
  const [spaceTags, setSpaceTags] = useState<string[]>([]);
  const [tags, setTags] = useState<TagInfo[]>([]);

  const [selection, setSelection] = useState<Set<string>>(new Set());
  const [anchorKey, setAnchorKey] = useState<string | null>(null);
  const [dragOverSpaceId, setDragOverSpaceId] = useState<string | null>(null);
  const [inspector, setInspector] = useState<InspectorTarget>({ type: "none" });
  const [toast, setToast] = useState<ToastState>(null);

  const selectedRefs = useMemo(() => refsFromSelection(selection), [selection]);
  const selectionLabel = useMemo(
    () => formatRefList(selectedRefs, chapterVerses[0]?.book_name),
    [selectedRefs, chapterVerses],
  );

  const refreshSpaces = useCallback(async () => {
    const list = await api.spacesList();
    setSpaces(list);
    if (activeSpaceId) {
      const items = await api.spacesItems(activeSpaceId);
      setSpaceItems(items);
      setSpaceTags(await api.spacesGetTags(activeSpaceId));
    }
  }, [activeSpaceId]);

  const loadChapter = useCallback(
    async (ed: string, book: string, ch: number) => {
      const verses = await api.readChapter(ed, book, ch);
      setChapterVerses(verses);
      if (verses.length === 0) {
        setError("Chapter not in demo fixture corpus.");
      }
    },
    [],
  );

  useEffect(() => {
    (async () => {
      try {
        const status = await api.init();
        setInit(status);
        setEditionId(status.default_edition_id);
        const [bookList, spaceList, tagList] = await Promise.all([
          api.books(),
          api.spacesList(),
          api.tagsList(),
        ]);
        setBooks(bookList);
        setSpaces(spaceList);
        setTags(tagList);
        await loadChapter(status.default_edition_id, "John", 3);
      } catch (e) {
        setError(String(e));
      } finally {
        setLoading(false);
      }
    })();
  }, [loadChapter]);

  useEffect(() => {
    const onKey = (ev: KeyboardEvent) => {
      if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === "k") {
        ev.preventDefault();
        searchRef.current?.focus();
        setNav("search");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (!activeSpaceId) return;
    (async () => {
      setSpaceItems(await api.spacesItems(activeSpaceId));
      setSpaceTags(await api.spacesGetTags(activeSpaceId));
    })();
  }, [activeSpaceId]);

  const runSearch = async () => {
    if (!searchQuery.trim()) return;
    setSearching(true);
    setError(null);
    try {
      const hits = await api.search(searchQuery, editionId);
      setSearchResults(hits);
      setNav("search");
    } catch (e) {
      setError(String(e));
    } finally {
      setSearching(false);
    }
  };

  const openHit = async (hit: SearchHit) => {
    setEditionId(hit.edition_id);
    setOsisId(hit.osis_id);
    setChapter(hit.chapter);
    setNav("bible");
    await loadChapter(hit.edition_id, hit.osis_id, hit.chapter);
    const key = verseKey(hit);
    setSelection(new Set([key]));
    setAnchorKey(key);
  };

  const onVerseClick = (
    verse: VerseDetail,
    ev: React.MouseEvent,
  ) => {
    const key = verseKey({
      edition_id: editionId,
      osis_id: verse.osis_id,
      chapter: verse.chapter,
      verse: verse.verse,
    });
    if (ev.shiftKey && anchorKey) {
      setSelection(selectRange(chapterVerses, anchorKey, key, editionId));
      return;
    }
    if (ev.metaKey || ev.ctrlKey) {
      setSelection(toggleInSet(selection, key));
      setAnchorKey(key);
      return;
    }
    setSelection(new Set([key]));
    setAnchorKey(key);
  };

  const payloadFromSelection = () =>
    JSON.stringify(
      refsFromSelection(selection).map((r) => ({ ...r, edition_id: editionId })),
    );

  const addSelectionToSpace = async (spaceId: string) => {
    if (selectedRefs.length === 0) return;
    try {
      await api.spacesAddItem(spaceId, selectedRefs);
      setToast({ kind: "message", text: "Passage added to Space." });
      if (activeSpaceId === spaceId) await refreshSpaces();
      else {
        setActiveSpaceId(spaceId);
        setNav("spaces");
      }
    } catch (e) {
      setError(String(e));
    }
  };

  const createSpaceAndCapture = async () => {
    const name = window.prompt("Name for new Space:", "Research");
    if (!name?.trim()) return;
    const space = await api.spacesCreate(name.trim());
    setSpaces(await api.spacesList());
    await addSelectionToSpace(space.id);
  };

  const removeItem = async (itemId: string) => {
    const removed = await api.spacesRemoveItem(itemId);
    setToast({ kind: "undo", text: "Passage removed.", item: removed });
    await refreshSpaces();
  };

  const onDropSpace = async (spaceId: string, data: string) => {
    try {
      const verses = JSON.parse(data) as typeof selectedRefs;
      await api.spacesAddItem(spaceId, verses);
      setToast({ kind: "message", text: "Dropped into Space." });
      setDragOverSpaceId(null);
      if (activeSpaceId === spaceId) await refreshSpaces();
    } catch (e) {
      setError(String(e));
    }
  };

  const inspectorSpace = spaces.find(
    (s) => inspector.type === "space" && s.id === inspector.spaceId,
  );

  return (
    <div className="app-shell">
      {init?.is_demo_fixture && (
        <div className="banner-demo" role="status">
          Demo fixture corpus only — not a complete Bible. Edition: {init.corpus_label}. FTS5:{" "}
          {init.fts5_available ? "available" : "unavailable"}.
        </div>
      )}

      <header className="top-bar">
        <span className="brand">Versefolio</span>
        <div className="search-global">
          <input
            ref={searchRef}
            type="search"
            placeholder="Search or reference (⌘K) — e.g. John 3:16, loved"
            aria-label="Search Scripture"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && runSearch()}
          />
        </div>
        <select
          aria-label="Theme"
          value={theme}
          onChange={(e) => setTheme(e.target.value as ThemeMode)}
        >
          <option value="system">System</option>
          <option value="light">Light</option>
          <option value="dark">Dark</option>
        </select>
        <select
          aria-label="Edition"
          value={editionId}
          onChange={async (e) => {
            const ed = e.target.value;
            setEditionId(ed);
            await api.settingsSet("default_edition_id", ed);
            await loadChapter(ed, osisId, chapter);
          }}
        >
          {init && (
            <>
              <option value="BSB">BSB (en)</option>
              <option value="LSG1910">LSG 1910 (fr)</option>
            </>
          )}
        </select>
      </header>

      {selection.size > 0 && (
        <div className="selection-bar" role="status">
          <span>
            {selection.size} selected — {selectionLabel}
          </span>
          <button
            type="button"
            draggable
            onDragStart={(e) => {
              e.dataTransfer.setData(DND_MIME, payloadFromSelection());
              e.dataTransfer.effectAllowed = "copy";
            }}
            aria-label="Drag selection to a Space"
          >
            Drag handle
          </button>
          <button type="button" onClick={() => createSpaceAndCapture()}>
            Add to new Space…
          </button>
          {spaces.map((s) => (
            <button key={s.id} type="button" onClick={() => addSelectionToSpace(s.id)}>
              Add to {s.name}
            </button>
          ))}
        </div>
      )}

      {error && (
        <div className="error-state" role="alert">
          {error}
          <button type="button" onClick={() => setError(null)} style={{ marginLeft: 8 }}>
            Dismiss
          </button>
        </div>
      )}

      <PanelGroup direction="horizontal" className="panels">
        <Panel defaultSize={16} minSize={12} className="panel">
          <div className="panel-header">Navigation</div>
          <div className="panel-body">
            <ul className="nav-list">
              {(
                [
                  ["search", "Search"],
                  ["bible", "Bible"],
                  ["spaces", "Spaces"],
                  ["tags", "Tags"],
                ] as const
              ).map(([id, label]) => (
                <li key={id}>
                  <button
                    type="button"
                    aria-current={nav === id ? "page" : undefined}
                    onClick={() => setNav(id)}
                  >
                    {label}
                  </button>
                </li>
              ))}
            </ul>
            {nav === "bible" && (
              <div style={{ marginTop: 12 }}>
                <label htmlFor="book-select" style={{ fontSize: "0.8rem" }}>
                  Book (fixture)
                </label>
                <select
                  id="book-select"
                  value={osisId}
                  style={{ width: "100%", marginTop: 4 }}
                  onChange={async (e) => {
                    const book = e.target.value;
                    setOsisId(book);
                    await loadChapter(editionId, book, chapter);
                  }}
                >
                  {books.map((b) => (
                    <option key={b.osis_id} value={b.osis_id}>
                      {editionId === "LSG1910" ? b.name_fr : b.name_en}
                    </option>
                  ))}
                </select>
                <label htmlFor="chapter-input" style={{ fontSize: "0.8rem", display: "block", marginTop: 8 }}>
                  Chapter
                </label>
                <input
                  id="chapter-input"
                  type="number"
                  min={1}
                  value={chapter}
                  onChange={async (e) => {
                    const ch = Number(e.target.value) || 1;
                    setChapter(ch);
                    await loadChapter(editionId, osisId, ch);
                  }}
                />
              </div>
            )}
            {nav === "spaces" && (
              <button
                type="button"
                style={{ marginTop: 12, width: "100%" }}
                onClick={async () => {
                  const name = window.prompt("Space name?");
                  if (!name) return;
                  await api.spacesCreate(name);
                  setSpaces(await api.spacesList());
                }}
              >
                + New Space
              </button>
            )}
          </div>
        </Panel>

        <PanelResizeHandle className="resize-handle" />

        <Panel minSize={35} className="panel">
          <div className="panel-header">
            {nav === "search" && "Search results"}
            {nav === "bible" && "Reader"}
            {nav === "spaces" && "Spaces workspace"}
            {nav === "tags" && "Tags"}
          </div>
          <div className="panel-body">
            {loading && <div className="empty-state">Loading…</div>}

            {!loading && nav === "search" && (
              <>
                <button type="button" onClick={runSearch} disabled={searching}>
                  {searching ? "Searching…" : "Search"}
                </button>
                {searchResults.length === 0 ? (
                  <div className="empty-state">Enter a query or reference.</div>
                ) : (
                  <ul style={{ listStyle: "none", padding: 0 }}>
                    {searchResults.map((hit) => {
                      const key = verseKey(hit);
                      const selected = selection.has(key);
                      return (
                        <li key={key} className="passage-item">
                          <button
                            type="button"
                            className="verse-num"
                            aria-pressed={selected}
                            onClick={(e) => {
                              e.stopPropagation();
                              onVerseClick(hit, e);
                            }}
                          >
                            {hit.chapter}:{hit.verse}
                          </button>{" "}
                          <span className="match-mode">{hit.match_mode}</span>{" "}
                          <button type="button" className="list-btn" onClick={() => openHit(hit)}>
                            <strong>
                              {hit.book_name} {hit.chapter}:{hit.verse}
                            </strong>
                            <div className="verse-text">{hit.display_text}</div>
                          </button>
                        </li>
                      );
                    })}
                  </ul>
                )}
              </>
            )}

            {!loading && nav === "bible" && (
              <article className="reader" aria-label="Bible reader">
                {chapterVerses.length === 0 ? (
                  <div className="empty-state">No verses for this chapter in the fixture.</div>
                ) : (
                  chapterVerses.map((v) => {
                    const key = verseKey({
                      edition_id: editionId,
                      osis_id: v.osis_id,
                      chapter: v.chapter,
                      verse: v.verse,
                    });
                    return (
                      <div
                        key={key}
                        className={`verse-row ${selection.has(key) ? "selected" : ""}`}
                      >
                        <button
                          type="button"
                          className="verse-num"
                          aria-pressed={selection.has(key)}
                          onClick={(e) => onVerseClick(v, e)}
                        >
                          {v.verse}
                        </button>
                        <p className="verse-text">{v.display_text}</p>
                      </div>
                    );
                  })
                )}
              </article>
            )}

            {!loading && nav === "spaces" && (
              <div>
                {spaces.length === 0 ? (
                  <div className="empty-state">Create a Space to collect passages.</div>
                ) : (
                  spaces.map((space) => (
                    <div
                      key={space.id}
                      className={`space-card ${dragOverSpaceId === space.id ? "drop-target" : ""}`}
                      onDragOver={(e) => {
                        if (e.dataTransfer.types.includes(DND_MIME)) {
                          e.preventDefault();
                          setDragOverSpaceId(space.id);
                        }
                      }}
                      onDragLeave={() => setDragOverSpaceId(null)}
                      onDrop={(e) => {
                        e.preventDefault();
                        const data = e.dataTransfer.getData(DND_MIME);
                        if (data) void onDropSpace(space.id, data);
                      }}
                    >
                      <button
                        type="button"
                        className="list-btn"
                        aria-selected={activeSpaceId === space.id}
                        onClick={() => {
                          setActiveSpaceId(space.id);
                          setInspector({ type: "space", spaceId: space.id });
                        }}
                      >
                        <strong>{space.name}</strong>
                        <div style={{ fontSize: "0.85rem", color: "var(--text-muted)" }}>
                          {space.item_count} passages
                        </div>
                      </button>
                      {activeSpaceId === space.id && (
                        <div style={{ marginTop: 8 }}>
                          {spaceItems.length === 0 ? (
                            <div className="empty-state">Drop verses here or use Add to Space.</div>
                          ) : (
                            spaceItems.map((item) => (
                              <div key={item.id} className="passage-item">
                                <button
                                  type="button"
                                  className="list-btn"
                                  onClick={() => setInspector({ type: "item", item })}
                                >
                                  {item.verses.map((v) => (
                                    <div key={verseKey(v)}>
                                      {v.book_name} {v.chapter}:{v.verse} — {v.display_text.slice(0, 80)}
                                      …
                                    </div>
                                  ))}
                                </button>
                                <div style={{ display: "flex", gap: 8, marginTop: 4 }}>
                                  <button
                                    type="button"
                                    onClick={async () => {
                                      const v = item.verses[0];
                                      if (!v) return;
                                      setEditionId(v.edition_id);
                                      setOsisId(v.osis_id);
                                      setChapter(v.chapter);
                                      setNav("bible");
                                      await loadChapter(v.edition_id, v.osis_id, v.chapter);
                                    }}
                                  >
                                    Open in reader
                                  </button>
                                  <button type="button" onClick={() => removeItem(item.id)}>
                                    Remove
                                  </button>
                                </div>
                              </div>
                            ))
                          )}
                        </div>
                      )}
                    </div>
                  ))
                )}
              </div>
            )}

            {!loading && nav === "tags" && (
              <div>
                {tags.length === 0 ? (
                  <div className="empty-state">Tags appear when you add them in the inspector.</div>
                ) : (
                  tags.map((t) => (
                    <span key={t.id} className="tag-chip">
                      {t.name}
                    </span>
                  ))
                )}
              </div>
            )}
          </div>
        </Panel>

        <PanelResizeHandle className="resize-handle" />

        <Panel defaultSize={22} minSize={18} className="panel inspector">
          <div className="panel-header">Inspector</div>
          <div className="panel-body">
            {inspector.type === "space" && inspectorSpace && (
              <SpaceInspector
                space={inspectorSpace}
                tags={spaceTags}
                onSave={async (name, note, tagsCsv) => {
                  await api.spacesUpdate(inspector.spaceId, name, note);
                  await api.spacesSetTags(
                    inspector.spaceId,
                    tagsCsv
                      .split(",")
                      .map((t) => t.trim())
                      .filter(Boolean),
                  );
                  await refreshSpaces();
                  setSpaces(await api.spacesList());
                  setTags(await api.tagsList());
                }}
              />
            )}
            {inspector.type === "item" && (
              <ItemInspector
                item={inspector.item}
                onSave={async (note, tagsCsv) => {
                  await api.spacesUpdateItemNote(inspector.item.id, note || null);
                  await api.itemSetTags(
                    inspector.item.id,
                    tagsCsv
                      .split(",")
                      .map((t) => t.trim())
                      .filter(Boolean),
                  );
                  await refreshSpaces();
                  setTags(await api.tagsList());
                }}
              />
            )}
            {inspector.type === "none" && (
              <div className="empty-state">Select a Space or captured passage.</div>
            )}

            <div className="disabled-feature" aria-disabled="true">
              <strong>Lexicon (milestone 0.2)</strong>
              <p>Strong&apos;s lookup and original-language inspector are not available in 0.1A.</p>
            </div>
          </div>
        </Panel>
      </PanelGroup>

      {toast && (
        <div className="toast" role="status">
          <span>{toast.text}</span>
          {toast.kind === "undo" && (
            <button
              type="button"
              onClick={async () => {
                await api.spacesRestoreItem(toast.item);
                setToast(null);
                await refreshSpaces();
              }}
            >
              Undo
            </button>
          )}
          <button type="button" onClick={() => setToast(null)}>
            Close
          </button>
        </div>
      )}
    </div>
  );
}

function SpaceInspector({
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
    <div>
      <label htmlFor="space-name">Space name</label>
      <input id="space-name" value={name} onChange={(e) => setName(e.target.value)} />
      <label htmlFor="space-note">Space note</label>
      <textarea
        id="space-note"
        rows={4}
        value={note}
        onChange={(e) => setNote(e.target.value)}
      />
      <label htmlFor="space-tags">Tags (comma-separated)</label>
      <input id="space-tags" value={tagsCsv} onChange={(e) => setTagsCsv(e.target.value)} />
      <button type="button" style={{ marginTop: 8 }} onClick={() => onSave(name, note, tagsCsv)}>
        Save
      </button>
    </div>
  );
}

function ItemInspector({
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
    <div>
      <p style={{ fontSize: "0.9rem" }}>Passage capture</p>
      <label htmlFor="item-note">Passage note</label>
      <textarea id="item-note" rows={4} value={note} onChange={(e) => setNote(e.target.value)} />
      <label htmlFor="item-tags">Tags (comma-separated)</label>
      <input id="item-tags" value={tagsCsv} onChange={(e) => setTagsCsv(e.target.value)} />
      <button type="button" style={{ marginTop: 8 }} onClick={() => onSave(note, tagsCsv)}>
        Save
      </button>
    </div>
  );
}