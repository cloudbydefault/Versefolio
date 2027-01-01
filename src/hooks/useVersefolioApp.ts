import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "../api/client";
import { writeDndPayload } from "../lib/dndPayload";
import { moveItemByDelta } from "../lib/reorderSpaceItems";
import {
  findAutoExtendCandidates,
  findSameChapterPassageItems,
  passagesMergeCompatible,
} from "../lib/passageVerses";
import type { PassageMutationUndo, SpaceSearchHit, VerseRef } from "../types";
import {
  formatRefList,
  refsFromSelection,
  selectRange,
  toggleInSet,
} from "../lib/selection";
import { isStrongQuery, olEditionForBook } from "../lib/olEdition";
import type {
  AppInitStatus,
  BookInfo,
  CenterView,
  OlToken,
  SearchHit,
  SearchSuggestion,
  SpaceItemDetail,
  SpaceSummary,
  TagInfo,
  VerseDetail,
  VerseHighlight,
} from "../types";
import { DND_MIME, verseKey } from "../types";

export type ToastState =
  | { kind: "message"; text: string; tone?: "default" | "success" | "error" }
  | { kind: "undo"; text: string; item: SpaceItemDetail }
  | { kind: "undo_bulk"; text: string; items: SpaceItemDetail[] }
  | { kind: "undo_passage"; text: string; undo: PassageMutationUndo }
  | null;

export type PassageCapturePrompt = {
  spaceId: string;
  verses: VerseRef[];
  candidates: SpaceItemDetail[];
  bookName?: string;
};

export type InspectorTarget =
  | { type: "space"; spaceId: string }
  | { type: "item"; item: SpaceItemDetail }
  | { type: "selection" }
  | { type: "token"; token: OlToken }
  | { type: "none" };

export function useVersefolioApp(options?: { onExpandInspector?: () => void }) {
  const searchRef = useRef<HTMLInputElement>(null);

  const [init, setInit] = useState<AppInitStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [centerView, setCenterView] = useState<CenterView>("scripture");
  const [editionId, setEditionId] = useState("BSB");
  const [books, setBooks] = useState<BookInfo[]>([]);
  const [osisId, setOsisId] = useState("John");
  const [chapter, setChapter] = useState(3);
  const [chapterVerses, setChapterVerses] = useState<VerseDetail[]>([]);
  const [chapterHighlights, setChapterHighlights] = useState<VerseHighlight[]>([]);
  const [olChapterTokens, setOlChapterTokens] = useState<OlToken[]>([]);
  const [translationAnnotations, setTranslationAnnotations] = useState<
    import("../types").TranslationWordAnnotation[]
  >([]);
  const [editionStrongAvailable, setEditionStrongAvailable] = useState(false);

  const [searchQuery, setSearchQuery] = useState("");
  const [searchResults, setSearchResults] = useState<SearchHit[]>([]);
  const [searchTotal, setSearchTotal] = useState(0);
  const [searchOffset, setSearchOffset] = useState(0);
  const [searchSuggestions, setSearchSuggestions] = useState<SearchSuggestion[]>([]);
  const [suggestIndex, setSuggestIndex] = useState(-1);
  const [searchTestament, setSearchTestament] = useState<"" | "OT" | "NT">("");
  const [searchSort, setSearchSort] = useState<"relevance" | "canonical">("relevance");
  const [matchTerms, setMatchTerms] = useState<string[]>([]);
  const [noResultSuggestions, setNoResultSuggestions] = useState<SearchSuggestion[]>([]);
  const [searchHistory, setSearchHistory] = useState<string[]>(() => {
    try {
      return JSON.parse(localStorage.getItem("vf-search-history") ?? "[]") as string[];
    } catch {
      return [];
    }
  });
  const [searching, setSearching] = useState(false);
  const [lastSearchQuery, setLastSearchQuery] = useState("");
  const [strongSearchResults, setStrongSearchResults] = useState<OlToken[]>([]);
  const [searchLexical, setSearchLexical] = useState(false);
  const [scrollToVerseKey, setScrollToVerseKey] = useState<string | null>(null);
  const searchReq = useRef(0);

  const [spaces, setSpaces] = useState<SpaceSummary[]>([]);
  const [activeSpaceId, setActiveSpaceId] = useState<string | null>(null);
  const [spaceItems, setSpaceItems] = useState<SpaceItemDetail[]>([]);
  const [spaceTags, setSpaceTags] = useState<string[]>([]);
  const [tags, setTags] = useState<TagInfo[]>([]);

  const [selection, setSelection] = useState<Set<string>>(new Set());
  const [selectionTexts, setSelectionTexts] = useState<Map<string, string>>(
    new Map(),
  );
  const [anchorKey, setAnchorKey] = useState<string | null>(null);
  const [dragOverSpaceId, setDragOverSpaceId] = useState<string | null>(null);
  const [selectedItemIds, setSelectedItemIds] = useState<string[]>([]);
  const [spaceItemFilter, setSpaceItemFilter] = useState<"all" | "passage" | "lexical" | "note">("all");
  const [spaceSearchQuery, setSpaceSearchQuery] = useState("");
  const [spaceSearchHits, setSpaceSearchHits] = useState<SpaceSearchHit[]>([]);
  const [editingNoteId, setEditingNoteId] = useState<string | null>(null);
  const [spaceBreadcrumb, setSpaceBreadcrumb] = useState<SpaceSummary[]>([]);
  const [spaceContextMenu, setSpaceContextMenu] = useState<{
    space: SpaceSummary;
    x: number;
    y: number;
  } | null>(null);
  const [pendingDeleteSpace, setPendingDeleteSpace] = useState<SpaceSummary | null>(null);
  const [itemContextMenu, setItemContextMenu] = useState<{
    item: SpaceItemDetail;
    x: number;
    y: number;
  } | null>(null);
  const [dragOverInvalidSpaceId, setDragOverInvalidSpaceId] = useState<string | null>(null);
  const noteFlushRef = useRef<(() => Promise<void>) | null>(null);
  const noteCancelRef = useRef<(() => void) | null>(null);
  const [inspector, setInspector] = useState<InspectorTarget>({ type: "none" });
  const [toast, setToast] = useState<ToastState>(null);
  const [createSpaceOpen, setCreateSpaceOpen] = useState(false);
  const [createSubSpaceParent, setCreateSubSpaceParent] = useState<SpaceSummary | null>(null);
  const [passageCapturePrompt, setPassageCapturePrompt] =
    useState<PassageCapturePrompt | null>(null);
  const [addToExistingPrompt, setAddToExistingPrompt] =
    useState<PassageCapturePrompt | null>(null);
  const [mergePassagesPrompt, setMergePassagesPrompt] = useState<SpaceItemDetail[] | null>(
    null,
  );
  const [editPassageState, setEditPassageState] = useState<{
    item: SpaceItemDetail;
    pendingAdd: VerseRef[];
    chapterVerses: VerseDetail[];
  } | null>(null);

  const selectedRefs = useMemo(() => refsFromSelection(selection), [selection]);
  const selectionLabel = useMemo(
    () => formatRefList(selectedRefs, chapterVerses[0]?.book_name),
    [selectedRefs, chapterVerses],
  );

  const bookLabel = useCallback(
    (b: BookInfo) => (editionId === "LSG1910" ? b.name_fr : b.name_en),
    [editionId],
  );

  const currentBookName = useMemo(() => {
    const b = books.find((x) => x.osis_id === osisId);
    return b ? bookLabel(b) : osisId;
  }, [books, osisId, bookLabel]);

  const refreshSpaces = useCallback(async () => {
    const list = await api.spacesList();
    setSpaces(list);
    if (activeSpaceId) {
      const items = await api.spacesItems(activeSpaceId);
      setSpaceItems(items);
      setSpaceTags(await api.spacesGetTags(activeSpaceId));
    }
  }, [activeSpaceId]);

  const chapterLoadSeq = useRef(0);

  const loadChapter = useCallback(async (ed: string, book: string, ch: number) => {
    const verses = await api.readChapter(ed, book, ch);
    setChapterVerses(verses);
    if (verses.length === 0) {
      setError("This chapter is not available in the active library.");
    } else {
      setError(null);
    }
    const olEd = olEditionForBook(book);
    if (olEd) {
      try {
        const useMapped =
          olEd === "TAHOT" && (ed === "BSB" || ed === "LSG1910");
        setOlChapterTokens(
          await api.readOlChapter(olEd, book, ch, useMapped ? ed : undefined),
        );
      } catch {
        setOlChapterTokens([]);
      }
    } else {
      setOlChapterTokens([]);
    }
    if (ed === "LSG1910") {
      try {
        setTranslationAnnotations(
          await api.readTranslationAnnotations(ed, book, ch),
        );
      } catch {
        setTranslationAnnotations([]);
      }
    } else {
      setTranslationAnnotations([]);
    }
    const key = `last_read:${ed}`;
    void api.settingsSet(key, JSON.stringify({ osis_id: book, chapter: ch }));
    try {
      setChapterHighlights(await api.highlightsForChapter(ed, book, ch));
    } catch {
      setChapterHighlights([]);
    }
    return verses;
  }, []);

  const refreshEditionStrongAvailability = useCallback(
    async (opts?: { reloadChapter?: boolean }) => {
      try {
        const has = await api.editionHasTranslationStrong("LSG1910");
        setEditionStrongAvailable(has);
        const reload = opts?.reloadChapter ?? true;
        if (reload && editionId === "LSG1910" && osisId && chapter) {
          await loadChapter(editionId, osisId, chapter);
        }
      } catch {
        setEditionStrongAvailable(false);
      }
    },
    [editionId, osisId, chapter, loadChapter],
  );

  useEffect(() => {
    (async () => {
      const bootSeq = ++chapterLoadSeq.current;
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
        let startBook = "John";
        let startChapter = 3;
        try {
          const raw = await api.settingsGet(`last_read:${status.default_edition_id}`);
          if (raw) {
            const last = JSON.parse(raw) as { osis_id: string; chapter: number };
            if (last.osis_id && last.chapter) {
              startBook = last.osis_id;
              startChapter = last.chapter;
            }
          }
        } catch {
          /* use default */
        }
        setOsisId(startBook);
        setChapter(startChapter);
        void api
          .editionHasTranslationStrong("LSG1910")
          .then(setEditionStrongAvailable)
          .catch(() => setEditionStrongAvailable(false));
        if (bootSeq === chapterLoadSeq.current) {
          await loadChapter(status.default_edition_id, startBook, startChapter);
        }
      } catch (e) {
        setError(String(e));
      } finally {
        if (bootSeq === chapterLoadSeq.current) {
          setLoading(false);
        }
      }
    })();
  }, [loadChapter]);

  useEffect(() => {
    const onKey = (ev: KeyboardEvent) => {
      if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === "k") {
        ev.preventDefault();
        searchRef.current?.focus();
        return;
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key === "Escape") clearSelection();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (centerView !== "scripture" && centerView !== "search") {
      clearSelection();
    }
  }, [centerView]);

  useEffect(() => {
    if (selectedRefs.length > 0) {
      setInspector((prev) =>
        prev.type === "space" || prev.type === "item" ? prev : { type: "selection" },
      );
    }
  }, [selectedRefs.length]);

  useEffect(() => {
    if (!activeSpaceId) {
      setSpaceItems([]);
      setSpaceTags([]);
      return;
    }
    (async () => {
      setSpaceItems(await api.spacesItems(activeSpaceId));
      setSpaceTags(await api.spacesGetTags(activeSpaceId));
    })();
  }, [activeSpaceId]);

  const rememberSelectionText = (key: string, text: string) => {
    setSelectionTexts((prev) => {
      const next = new Map(prev);
      next.set(key, text);
      return next;
    });
  };

  const onVerseClick = (
    verse: VerseDetail,
    edition: string,
    ev: React.MouseEvent,
    contextVerses: VerseDetail[] = chapterVerses,
  ) => {
    const key = verseKey({
      edition_id: edition,
      osis_id: verse.osis_id,
      chapter: verse.chapter,
      verse: verse.verse,
    });
    rememberSelectionText(key, verse.display_text);

    if (ev.shiftKey && anchorKey) {
      const range = selectRange(contextVerses, anchorKey, key, edition);
      setSelection((prev) => {
        const next = new Set(prev);
        range.forEach((k) => next.add(k));
        return next;
      });
      contextVerses.forEach((v) => {
        const k = verseKey({ ...v, edition_id: edition });
        rememberSelectionText(k, v.display_text);
      });
      setInspector((p) => (p.type === "none" ? { type: "selection" } : p));
      return;
    }
    if (ev.metaKey || ev.ctrlKey) {
      setSelection(toggleInSet(selection, key));
      setAnchorKey(key);
      setInspector((p) => (p.type === "none" ? { type: "selection" } : p));
      return;
    }
    setSelection((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
    setAnchorKey(key);
    setInspector((p) => (p.type === "none" ? { type: "selection" } : p));
  };

  const clearSelection = () => {
    setSelection(new Set());
    setAnchorKey(null);
    setInspector((p) => (p.type === "selection" ? { type: "none" } : p));
  };

  const openCrossReferences = () => {
    if (selectedRefs.length === 0) return;
    setInspector({ type: "selection" });
    options?.onExpandInspector?.();
    requestAnimationFrame(() => {
      document
        .getElementById("inspector-cross-references")
        ?.scrollIntoView({ behavior: "smooth", block: "nearest" });
    });
  };

  const startDragSelection = (e: React.DragEvent) => {
    if (selectedRefs.length === 0) return;
    writeDndPayload(
      e.dataTransfer,
      { kind: "verses", refs: selectedRefs },
      `${selectedRefs.length} verse${selectedRefs.length === 1 ? "" : "s"} selected`,
    );
  };

  const captureVersesToSpace = async (
    spaceId: string,
    verses: VerseRef[],
    opts?: { forceSeparate?: boolean; successMessage?: string },
  ): Promise<boolean> => {
    if (verses.length === 0) return false;
    const items =
      spaceId === activeSpaceId && spaceItems.length > 0
        ? spaceItems
        : await api.spacesItems(spaceId);
    const candidates = opts?.forceSeparate ? [] : findAutoExtendCandidates(items, verses);
    if (candidates.length > 0) {
      setPassageCapturePrompt({
        spaceId,
        verses,
        candidates,
        bookName: currentBookName,
      });
      return false;
    }
    try {
      await api.spacesAddItem(spaceId, verses);
      setToast({
        kind: "message",
        text: opts?.successMessage ?? "Passage added to Space.",
        tone: "success",
      });
      setSpaces(await api.spacesList());
      setActiveSpaceId(spaceId);
      await refreshSpaces();
      clearSelection();
      return true;
    } catch (e) {
      const msg = String(e);
      setToast({
        kind: "message",
        text: msg.toLowerCase().includes("already captured")
          ? "This passage is already in that Space."
          : msg,
        tone: "error",
      });
      return false;
    }
  };

  const confirmExtendPassage = async (itemId: string, verses: VerseRef[], spaceId: string) => {
    try {
      const result = await api.spacesPassageExtend(itemId, verses);
      setToast({
        kind: "undo_passage",
        text: "Passage extended.",
        undo: result.undo,
      });
      setSpaces(await api.spacesList());
      setActiveSpaceId(spaceId);
      await refreshSpaces();
      setPassageCapturePrompt(null);
      setAddToExistingPrompt(null);
      clearSelection();
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
    }
  };

  const confirmSeparatePassage = async (spaceId: string, verses: VerseRef[]) => {
    const ok = await captureVersesToSpace(spaceId, verses, { forceSeparate: true });
    if (ok) {
      setPassageCapturePrompt(null);
      setAddToExistingPrompt(null);
    }
  };

  const addSelectionToSpace = async (spaceId: string) => {
    if (selectedRefs.length === 0) return;
    await captureVersesToSpace(spaceId, selectedRefs);
  };

  const openAddToExistingPassage = async () => {
    if (selectedRefs.length === 0 || !activeSpaceId) return;
    const items =
      spaceItems.length > 0 ? spaceItems : await api.spacesItems(activeSpaceId);
    const candidates = findSameChapterPassageItems(items, selectedRefs);
    if (candidates.length === 0) {
      setToast({
        kind: "message",
        text: "No compatible passage in this Space.",
        tone: "error",
      });
      return;
    }
    setAddToExistingPrompt({
      spaceId: activeSpaceId,
      verses: selectedRefs,
      candidates,
      bookName: currentBookName,
    });
  };

  const createSpace = async (name: string, capture = false) => {
    const space = await api.spacesCreate(name.trim());
    setSpaces(await api.spacesList());
    setActiveSpaceId(space.id);
    setCenterView("space");
    setInspector({ type: "space", spaceId: space.id });
    if (capture && selectedRefs.length > 0) {
      await addSelectionToSpace(space.id);
    }
    setCreateSpaceOpen(false);
  };

  const removeItem = async (itemId: string) => {
    const removed = await api.spacesRemoveItem(itemId);
    setToast({ kind: "undo", text: "Passage removed.", item: removed });
    await refreshSpaces();
  };

  const onDropSpace = async (spaceId: string, data: string) => {
    try {
      const verses = JSON.parse(data) as typeof selectedRefs;
      await captureVersesToSpace(spaceId, verses, {
        successMessage: "Dropped into Space.",
      });
      setDragOverSpaceId(null);
    } catch (e) {
      const msg = String(e);
      if (msg.toLowerCase().includes("already captured")) {
        setToast({
          kind: "message",
          text: "Duplicate capture — already in this Space.",
          tone: "error",
        });
      } else {
        setError(msg);
      }
    }
  };

  const onTokenClick = (token: OlToken) => {
    setInspector({ type: "token", token });
  };

  const onAnnotatedWordClick = (
    ann: import("../types").TranslationWordAnnotation,
  ) => {
    const first = ann.strong_ids.split(/[,/]/)[0]?.trim() ?? "";
    if (!first) return;
    options?.onExpandInspector?.();
    setInspector({
      type: "token",
      token: {
        token_key: ann.annotation_key,
        edition_id: ann.edition_id,
        osis_id: ann.osis_id,
        chapter: ann.chapter,
        verse: Number.parseInt(ann.verse_label, 10) || 0,
        verse_label: ann.verse_label,
        position: String(ann.word_index),
        surface_text: ann.surface,
        transliteration: "",
        gloss_en: "",
        strong_classical: first,
        strong_extended: first,
        morphology: "",
        language: first.startsWith("H") ? "heb" : "grc",
        alignment_status: "translation_annotation",
        alignment_source_key: ann.source_ref,
      },
    });
  };

  const addLexicalToSpace = async (strong: string, lemma?: string, language?: string, label?: string) => {
    if (!activeSpaceId) {
      setCreateSpaceOpen(true);
      return;
    }
    try {
      await api.spacesAddLexicalItem(activeSpaceId, strong, lemma, language, label);
      setToast({ kind: "message", text: "Lexical entry added to Space.", tone: "success" });
      await refreshSpaces();
    } catch (e) {
      setError(String(e));
    }
  };

  const runSearch = async (offset = 0, edition = editionId) => {
    if (!searchQuery.trim()) return;
    const reqId = ++searchReq.current;
    setSearching(true);
    setError(null);
    if (offset === 0) {
      clearSelection();
    }
    try {
      const q = searchQuery.trim();
      if (isStrongQuery(q)) {
        const olEd =
          searchTestament === "OT"
            ? "TAHOT"
            : searchTestament === "NT"
              ? "SBLGNT"
              : undefined;
        const hits = await api.searchStrong(q, olEd, offset, 50);
        if (reqId !== searchReq.current) return;
        setStrongSearchResults(hits);
        setSearchResults([]);
        setSearchLexical(true);
        setSearchTotal(hits.length + offset);
        setSearchOffset(offset);
        setLastSearchQuery(q);
        setMatchTerms([q]);
        setNoResultSuggestions([]);
        setCenterView("search");
      } else {
        const page = await api.searchPage(searchQuery, edition, offset, 50, {
          testament: searchTestament || undefined,
          sort: searchSort,
        });
        if (reqId !== searchReq.current) return;
        setSearchResults(page.hits);
        setStrongSearchResults([]);
        setSearchLexical(false);
        setSearchTotal(page.total_estimate);
        setSearchOffset(offset);
        setLastSearchQuery(q);
        setMatchTerms(page.match_terms);
        setNoResultSuggestions(page.suggestions ?? []);
        setCenterView("search");
      }
      if (offset === 0) {
        const q = searchQuery.trim();
        setSearchHistory((prev) => {
          const next = [q, ...prev.filter((x) => x !== q)].slice(0, 12);
          localStorage.setItem("vf-search-history", JSON.stringify(next));
          return next;
        });
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setSearching(false);
    }
  };

  useEffect(() => {
    const q = searchQuery.trim();
    if (q.length < 2) {
      setSearchSuggestions([]);
      return;
    }
    const t = window.setTimeout(() => {
      const reqId = ++searchReq.current;
      void api.searchSuggest(q, editionId).then((s) => {
        if (reqId === searchReq.current) {
          setSearchSuggestions(s);
          setSuggestIndex(-1);
        }
      });
    }, 220);
    return () => window.clearTimeout(t);
  }, [searchQuery, editionId]);

  const openHit = async (hit: SearchHit) => {
    setEditionId(hit.edition_id);
    setOsisId(hit.osis_id);
    setChapter(hit.chapter);
    setCenterView("scripture");
    await loadChapter(hit.edition_id, hit.osis_id, hit.chapter);
    const key = verseKey(hit);
    setScrollToVerseKey(key);
    setSelection(new Set([key]));
    setAnchorKey(key);
    rememberSelectionText(key, hit.display_text);
  };

  const changeEdition = async (ed: string) => {
    clearSelection();
    setEditionId(ed);
    await api.settingsSet("default_edition_id", ed);
    await loadChapter(ed, osisId, chapter);
    if (centerView === "search" && lastSearchQuery) {
      void runSearch(searchOffset, ed);
    }
  };

  const changeChapter = async (ch: number) => {
    setChapter(ch);
    clearSelection();
    await loadChapter(editionId, osisId, ch);
  };

  const changeBook = async (book: string) => {
    setOsisId(book);
    clearSelection();
    setChapter(1);
    await loadChapter(editionId, book, 1);
  };

  const navigateTo = async (
    book: string,
    ch: number,
    verse?: number,
    explicitEditionId?: string,
  ) => {
    const seq = ++chapterLoadSeq.current;
    const ed = explicitEditionId ?? editionId;
    setEditionId(ed);
    setOsisId(book);
    setChapter(ch);
    setCenterView("scripture");
    clearSelection();
    const verses = await loadChapter(ed, book, ch);
    if (seq !== chapterLoadSeq.current) return;
    if (explicitEditionId && verses.length === 0) {
      setError(
        `The “${explicitEditionId}” translation is not available for ${book} ${ch}, or this passage is missing from the library.`,
      );
      setToast({
        kind: "message",
        text: `Could not open ${book} ${ch} in ${explicitEditionId}.`,
        tone: "error",
      });
      return;
    }
    if (verse !== undefined) {
      const key = verseKey({
        edition_id: ed,
        osis_id: book,
        chapter: ch,
        verse,
      });
      setScrollToVerseKey(key);
      setSelection(new Set([key]));
      setAnchorKey(key);
    } else {
      setScrollToVerseKey(null);
    }
  };

  const clearSearchHistory = () => {
    setSearchHistory([]);
    localStorage.removeItem("vf-search-history");
  };

  const stepChapter = async (delta: number) => {
    const next = await api.navigateChapter(editionId, osisId, chapter, delta);
    if (!next) return;
    await navigateTo(next.osis_id, next.chapter);
  };

  const copySelection = async () => {
    const lines = selectedRefs.map((r) => {
      const key = verseKey(r);
      const text = selectionTexts.get(key) ?? "";
      return `${r.osis_id} ${r.chapter}:${r.verse} — ${text}`;
    });
    const block = `${selectionLabel}\n\n${lines.join("\n")}`;
    await navigator.clipboard.writeText(block);
    setToast({ kind: "message", text: "Copied selection.", tone: "success" });
    clearSelection();
  };

  const openMergePassagesDialog = () => {
    const items = spaceItems.filter(
      (i) => selectedItemIds.includes(i.id) && i.item_kind === "passage",
    );
    if (!passagesMergeCompatible(items)) {
      setToast({
        kind: "message",
        text: "Select two or more passage captures from the same chapter and edition.",
        tone: "error",
      });
      return;
    }
    setMergePassagesPrompt(items);
  };

  const confirmMergePassages = async (primaryId: string) => {
    const items = mergePassagesPrompt;
    if (!items) return;
    const otherIds = items.filter((i) => i.id !== primaryId).map((i) => i.id);
    try {
      const result = await api.spacesPassageMerge(primaryId, otherIds);
      setToast({
        kind: "undo_passage",
        text: "Passages merged.",
        undo: result.undo,
      });
      setMergePassagesPrompt(null);
      setSelectedItemIds([]);
      await refreshSpaces();
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
    }
  };

  const openEditPassage = async (item: SpaceItemDetail) => {
    const v = item.verses[0];
    if (!v) return;
    let verses = chapterVerses;
    if (
      verses.length === 0 ||
      verses[0]?.osis_id !== v.osis_id ||
      verses[0]?.chapter !== v.chapter
    ) {
      verses = await api.readChapter(v.edition_id, v.osis_id, v.chapter);
    }
    const pendingAdd =
      selectedRefs.length > 0 &&
      selectedRefs.every(
        (r) =>
          r.edition_id === item.edition_id &&
          r.osis_id === v.osis_id &&
          r.chapter === v.chapter,
      )
        ? selectedRefs
        : [];
    setEditPassageState({ item, pendingAdd, chapterVerses: verses });
  };

  const saveEditedPassage = async (refs: VerseRef[]) => {
    if (!editPassageState) return;
    try {
      const result = await api.spacesPassageSetVerses(editPassageState.item.id, refs);
      setToast({
        kind: "undo_passage",
        text: "Passage updated.",
        undo: result.undo,
      });
      setEditPassageState(null);
      clearSelection();
      await refreshSpaces();
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
    }
  };

  const flushPendingNoteSave = useCallback(async () => {
    noteCancelRef.current?.();
    if (noteFlushRef.current) {
      await noteFlushRef.current();
    }
  }, []);

  useEffect(() => {
    if (centerView !== "space" && editingNoteId) {
      void flushPendingNoteSave().then(() => setEditingNoteId(null));
    }
  }, [centerView, editingNoteId, flushPendingNoteSave]);

  const registerNoteSaveHandlers = useCallback(
    (flush: () => Promise<void>, cancel: () => void) => {
      noteFlushRef.current = flush;
      noteCancelRef.current = cancel;
    },
    [],
  );

  const prepareForWorkspaceRestore = useCallback(async () => {
    if (noteFlushRef.current) {
      await noteFlushRef.current();
    }
    noteCancelRef.current?.();
    noteFlushRef.current = null;
    noteCancelRef.current = null;
  }, []);

  const refreshWorkspaceAfterRestore = useCallback(async () => {
    setEditingNoteId(null);
    setSelectedItemIds([]);
    setSpaceSearchHits([]);
    setSpaceSearchQuery("");
    setInspector({ type: "none" });
    const list = await api.spacesList();
    setSpaces(list);
    setTags(await api.tagsList());
    setActiveSpaceId(list[0]?.id ?? null);
    if (list[0]?.id) {
      setCenterView("space");
      setSpaceBreadcrumb(await api.spacesBreadcrumb(list[0].id));
      setSpaceItems(await api.spacesItems(list[0].id));
      setSpaceTags(await api.spacesGetTags(list[0].id));
    } else {
      setCenterView("scripture");
      setSpaceItems([]);
      setSpaceTags([]);
    }
    setToast({
      kind: "message",
      text: "Workspace restored. Personal data reloaded.",
      tone: "success",
    });
  }, []);

  const selectSpace = async (spaceId: string) => {
    await flushPendingNoteSave();
    setActiveSpaceId(spaceId);
    setCenterView("space");
    setInspector({ type: "space", spaceId });
    setEditingNoteId(null);
    setSelectedItemIds([]);
    setSpaceBreadcrumb(await api.spacesBreadcrumb(spaceId));
  };

  const setSpaceExpanded = async (spaceId: string, expanded: boolean) => {
    await api.spacesSetExpanded(spaceId, expanded);
    setSpaces(await api.spacesList());
  };

  const openSpaceContextMenu = (space: SpaceSummary, x: number, y: number) => {
    setSpaceContextMenu({ space, x, y });
  };

  const moveSpaceNode = async (spaceId: string, newParentId: string) => {
    try {
      await api.spacesMove(spaceId, newParentId);
      setSpaces(await api.spacesList());
      setToast({ kind: "message", text: "Space moved.", tone: "success" });
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
    }
  };

  const onDropVersesPayload = async (spaceId: string, verses: VerseRef[]) => {
    try {
      await captureVersesToSpace(spaceId, verses, {
        successMessage: "Dropped into Space.",
      });
      setDragOverSpaceId(null);
    } catch (e) {
      const msg = String(e);
      setToast({
        kind: "message",
        text: msg.toLowerCase().includes("already") ? "Duplicate capture." : msg,
        tone: "error",
      });
    }
  };

  const moveItemsToSpace = async (destSpaceId: string, itemIds: string[], mode: "move" | "copy") => {
    try {
      await api.spacesItemsMove(itemIds, destSpaceId, mode);
      setToast({
        kind: "message",
        text: mode === "copy" ? "Copied to Space." : "Moved to Space.",
        tone: "success",
      });
      setSpaces(await api.spacesList());
      if (activeSpaceId) await refreshSpaces();
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
    }
  };

  const runSpaceSearch = async (query: string, includeDescendants = true) => {
    setSpaceSearchQuery(query);
    if (!activeSpaceId || !query.trim()) {
      setSpaceSearchHits([]);
      return;
    }
    setSpaceSearchHits(await api.spacesSearch(activeSpaceId, query, includeDescendants));
  };

  const openCreateSubSpace = (parent: SpaceSummary) => {
    setCreateSubSpaceParent(parent);
  };

  const createChildSpace = async (parentId: string, name: string, description = "") => {
    try {
      await api.spacesSetExpanded(parentId, true);
      const sp = await api.spacesCreateChild(parentId, name, description || undefined);
      setSpaces(await api.spacesList());
      setCreateSubSpaceParent(null);
      await selectSpace(sp.id);
      setToast({
        kind: "message",
        text: `Sub-Space “${sp.name}” created.`,
        tone: "success",
      });
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
      throw e;
    }
  };

  const openNoteForEdit = async (itemId: string) => {
    await flushPendingNoteSave();
    setEditingNoteId(itemId);
  };

  const openItemContextMenu = (item: SpaceItemDetail, x: number, y: number) => {
    setItemContextMenu({ item, x, y });
  };

  const bulkTagSelected = async (raw: string) => {
    if (!activeSpaceId || selectedItemIds.length === 0) return;
    const tags = raw
      .split(",")
      .map((t) => t.trim())
      .filter(Boolean);
    if (tags.length === 0) return;
    await api.spacesItemsBulkTags(selectedItemIds, tags);
    await refreshSpaces();
    setTags(await api.tagsList());
    setToast({ kind: "message", text: "Tags applied.", tone: "success" });
  };

  const bulkRemoveSelected = async () => {
    if (selectedItemIds.length === 0) return;
    const removed: SpaceItemDetail[] = [];
    for (const id of selectedItemIds) {
      removed.push(await api.spacesRemoveItem(id));
    }
    setSelectedItemIds([]);
    await refreshSpaces();
    setToast({
      kind: "undo_bulk",
      text: `${removed.length} item${removed.length === 1 ? "" : "s"} removed.`,
      items: removed,
    });
  };

  const createNote = async (title: string) => {
    if (!activeSpaceId) return;
    await flushPendingNoteSave();
    const note = await api.spacesNoteCreate(activeSpaceId, title);
    await refreshSpaces();
    setEditingNoteId(note.id);
    setInspector({ type: "item", item: note });
  };

  const saveNote = async (
    itemId: string,
    title: string,
    bodyMarkdown: string,
    refs?: import("../types").SpaceNoteRef[],
  ) => {
    const updated = await api.spacesNoteUpdate(itemId, { title, bodyMarkdown, refs });
    setSpaceItems((items) => items.map((i) => (i.id === itemId ? updated : i)));
    if (inspector.type === "item" && inspector.item.id === itemId) {
      setInspector({ type: "item", item: updated });
    }
    void api.knowledgeTouchItem(itemId).catch(() => undefined);
    return updated;
  };

  const attachVerseRefsToNote = async (itemId: string, refs: VerseRef[]) => {
    const item = spaceItems.find((i) => i.id === itemId);
    if (!item) return;
    const noteRefs = [...(item.note_refs ?? [])];
    for (const r of refs) {
      noteRefs.push({
        ref_kind: "verse",
        edition_id: r.edition_id,
        osis_id: r.osis_id,
        chapter: r.chapter,
        verse: r.verse,
      });
    }
    await saveNote(itemId, item.title ?? "Untitled", item.body_markdown ?? "", noteRefs);
  };

  const reorderSpaceItems = async (orderedIds: string[]) => {
    if (!activeSpaceId) return;
    const snapshot = spaceItems;
    setSpaceItems(
      orderedIds
        .map((id, sort_order) => {
          const row = snapshot.find((i) => i.id === id);
          return row ? { ...row, sort_order } : null;
        })
        .filter((x): x is SpaceItemDetail => x != null),
    );
    try {
      await api.spacesItemsReorder(activeSpaceId, orderedIds);
      await refreshSpaces();
    } catch (e) {
      setSpaceItems(snapshot);
      throw e;
    }
  };

  const moveItemsByDelta = async (itemIds: string[], delta: number) => {
    const order = spaceItems.map((i) => i.id);
    try {
      await reorderSpaceItems(moveItemByDelta(order, itemIds, delta));
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
    }
  };

  const requestDeleteSpace = (space: SpaceSummary) => {
    setPendingDeleteSpace(space);
    setSpaceContextMenu(null);
  };

  const deleteSpaceWithStrategy = async (spaceId: string, strategy: string, moveItemsTo: string | null) => {
    await api.spacesDeleteWithStrategy(spaceId, strategy, moveItemsTo ?? undefined);
    if (activeSpaceId === spaceId) {
      setActiveSpaceId(null);
      setCenterView("scripture");
      setInspector({ type: "none" });
    }
    setSpaces(await api.spacesList());
    setPendingDeleteSpace(null);
    setToast({ kind: "message", text: "Space deleted.", tone: "default" });
  };

  const openStrongHit = async (hit: OlToken) => {
    setCenterView("scripture");
    await loadChapter(editionId, hit.osis_id, hit.chapter);
    setOsisId(hit.osis_id);
    setChapter(hit.chapter);
    const key = verseKey({
      edition_id: editionId,
      osis_id: hit.osis_id,
      chapter: hit.chapter,
      verse: hit.verse,
    });
    setScrollToVerseKey(key);
    onTokenClick(hit);
  };

  const highlightSelection = async (color: string) => {
    if (selectedRefs.length === 0) return;
    const verses = [...new Set(selectedRefs.map((r) => r.verse))].sort((a, b) => a - b);
    try {
      await api.highlightsUpsert(editionId, osisId, chapter, verses, color);
      setChapterHighlights(await api.highlightsForChapter(editionId, osisId, chapter));
      clearSelection();
      setToast({ kind: "message", text: "Highlight saved.", tone: "success" });
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
    }
  };

  const removeHighlightFromSelection = async () => {
    if (selectedRefs.length === 0) return;
    const verses = [...new Set(selectedRefs.map((r) => r.verse))];
    try {
      await api.highlightsRemove(editionId, osisId, chapter, verses);
      setChapterHighlights(await api.highlightsForChapter(editionId, osisId, chapter));
      clearSelection();
      setToast({ kind: "message", text: "Highlight removed.", tone: "success" });
    } catch (e) {
      setToast({ kind: "message", text: String(e), tone: "error" });
    }
  };

  const openCaptureInReader = async (item: SpaceItemDetail) => {
    if (item.item_kind === "lexical") {
      setCenterView("lexicon");
      setInspector({ type: "item", item });
      return;
    }
    const v = item.verses[0];
    if (!v) return;
    setEditionId(v.edition_id);
    setOsisId(v.osis_id);
    setChapter(v.chapter);
    setCenterView("scripture");
    await loadChapter(v.edition_id, v.osis_id, v.chapter);
    const keys = new Set(item.verses.map((x) => verseKey(x)));
    setSelection(keys);
    item.verses.forEach((x) => rememberSelectionText(verseKey(x), x.display_text));
  };

  return {
    searchRef,
    init,
    loading,
    error,
    setError,
    centerView,
    setCenterView,
    editionId,
    setEditionId,
    changeEdition,
    books,
    bookLabel,
    currentBookName,
    osisId,
    setOsisId,
    chapter,
    setChapter,
    chapterVerses,
    chapterHighlights,
    setChapterHighlights,
    olChapterTokens,
    translationAnnotations,
    editionStrongAvailable,
    searchQuery,
    setSearchQuery,
    searchResults,
    searchTotal,
    searchOffset,
    setSearchOffset,
    searchSuggestions,
    suggestIndex,
    setSuggestIndex,
    searchTestament,
    setSearchTestament,
    searchSort,
    setSearchSort,
    matchTerms,
    noResultSuggestions,
    strongSearchResults,
    searchLexical,
    searchHistory,
    clearSearchHistory,
    scrollToVerseKey,
    setScrollToVerseKey,
    searching,
    lastSearchQuery,
    runSearch,
    openHit,
    spaces,
    activeSpaceId,
    spaceItems,
    spaceTags,
    tags,
    selection,
    selectionLabel,
    selectedRefs,
    selectionTexts,
    anchorKey,
    dragOverSpaceId,
    setDragOverSpaceId,
    inspector,
    setInspector,
    toast,
    setToast,
    createSpaceOpen,
    setCreateSpaceOpen,
    createSubSpaceParent,
    setCreateSubSpaceParent,
    openCreateSubSpace,
    onVerseClick,
    onTokenClick,
    onAnnotatedWordClick,
    openStrongHit,
    addLexicalToSpace,
    clearSelection,
    openCrossReferences,
    startDragSelection,
    addSelectionToSpace,
    createSpace,
    removeItem,
    onDropSpace,
    onDropVersesPayload,
    moveItemsToSpace,
    moveSpaceNode,
    setSpaceExpanded,
    openSpaceContextMenu,
    spaceContextMenu,
    setSpaceContextMenu,
    selectedItemIds,
    setSelectedItemIds,
    spaceItemFilter,
    setSpaceItemFilter,
    spaceSearchQuery,
    spaceSearchHits,
    runSpaceSearch,
    editingNoteId,
    setEditingNoteId,
    createChildSpace,
    createNote,
    saveNote,
    attachVerseRefsToNote,
    reorderSpaceItems,
    moveItemsByDelta,
    spaceBreadcrumb,
    setSpaceItems,
    pendingDeleteSpace,
    setPendingDeleteSpace,
    deleteSpaceWithStrategy,
    requestDeleteSpace,
    itemContextMenu,
    setItemContextMenu,
    openItemContextMenu,
    openNoteForEdit,
    bulkTagSelected,
    bulkRemoveSelected,
    flushPendingNoteSave,
    registerNoteSaveHandlers,
    prepareForWorkspaceRestore,
    refreshWorkspaceAfterRestore,
    dragOverInvalidSpaceId,
    setDragOverInvalidSpaceId,
    loadChapter,
    changeBook,
    changeChapter,
    navigateTo,
    stepChapter,
    copySelection,
    highlightSelection,
    removeHighlightFromSelection,
    captureVersesToSpace,
    passageCapturePrompt,
    setPassageCapturePrompt,
    addToExistingPrompt,
    setAddToExistingPrompt,
    confirmExtendPassage,
    confirmSeparatePassage,
    openAddToExistingPassage,
    mergePassagesPrompt,
    setMergePassagesPrompt,
    openMergePassagesDialog,
    confirmMergePassages,
    editPassageState,
    setEditPassageState,
    openEditPassage,
    saveEditedPassage,
    selectSpace,
    openCaptureInReader,
    refreshSpaces,
    refreshEditionStrongAvailability,
    setTags,
    DND_MIME,
  };
}