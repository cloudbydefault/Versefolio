import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../api/client";
import {
  closeTabInSession,
  createTab,
  defaultSession,
  defaultTabTitle,
  isResearchTabView,
  parseResearchSession,
  reopenClosedTab,
  RESEARCH_SESSION_KEY,
  reorderTabs,
} from "../lib/researchTabsLogic";
import type { useVersefolioApp } from "./useVersefolioApp";
import { editionUnavailableMessage, scriptureTabStateFromRef } from "../lib/scriptureNavigation";
import type {
  CenterView,
  ResearchSessionV1,
  ResearchTab,
  ResearchTabKind,
  VerseRef,
} from "../types";

type App = ReturnType<typeof useVersefolioApp>;

export function useResearchTabs(app: App) {
  const [session, setSession] = useState<ResearchSessionV1>(defaultSession);
  const hydrated = useRef(false);
  const restoring = useRef(false);
  const saveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const activeTab = session.tabs.find((t) => t.id === session.activeTabId) ?? session.tabs[0];

  const captureActiveTab = useCallback((): ResearchTab | null => {
    if (!activeTab) return null;
    const base = { ...activeTab };
    switch (activeTab.kind) {
      case "scripture":
        base.scripture = {
          editionId: app.editionId,
          osisId: app.osisId,
          chapter: app.chapter,
        };
        base.title = app.currentBookName
          ? `${app.currentBookName} ${app.chapter}`
          : defaultTabTitle("scripture");
        break;
      case "search":
        base.search = {
          query: app.searchQuery,
          testament: app.searchTestament,
          sort: app.searchSort,
          offset: app.searchOffset,
          editionId: app.editionId,
        };
        base.title = app.searchQuery.trim() ? app.searchQuery.trim().slice(0, 40) : defaultTabTitle("search");
        break;
      case "space": {
        const sp = app.spaces.find((s) => s.id === app.activeSpaceId);
        base.space = {
          spaceId: app.activeSpaceId,
          editingNoteId: app.editingNoteId,
          itemFilter: app.spaceItemFilter,
          searchQuery: app.spaceSearchQuery,
        };
        base.title = sp?.name ?? defaultTabTitle("space");
        break;
      }
      case "lexicon":
        base.lexicon = lexiconStateRef.current;
        base.title = lexiconStateRef.current.selectedStrong
          ? lexiconStateRef.current.selectedStrong
          : defaultTabTitle("lexicon");
        break;
      case "knowledge":
        base.knowledge = knowledgeStateRef.current;
        base.title = knowledgeStateRef.current.query.trim()
          ? knowledgeStateRef.current.query.trim().slice(0, 32)
          : defaultTabTitle("knowledge");
        break;
      case "highlights":
        base.highlights = highlightsStateRef.current;
        base.title = defaultTabTitle("highlights");
        break;
      case "explorer":
        base.explorer = explorerStateRef.current;
        base.title = defaultTabTitle("explorer");
        break;
      case "person":
        if (base.person) base.title = base.person.title.slice(0, 36);
        break;
      case "place":
        if (base.place) base.title = base.place.title.slice(0, 36);
        break;
      case "event":
        if (base.event) base.title = base.event.title.slice(0, 36);
        break;
      case "map":
        base.title = defaultTabTitle("map");
        break;
    }
    return base;
  }, [activeTab, app]);

  const lexiconStateRef = useRef({ query: "", selectedStrong: null as string | null });
  const knowledgeStateRef = useRef({
    query: "",
    docTypes: [] as string[],
    sort: "relevance" as "relevance" | "modified",
    spaceId: null as string | null,
  });
  const highlightsStateRef = useRef({ colorFilter: "", query: "" });
  const explorerStateRef = useRef({
    subview: "people" as import("../types").ExplorerSubview,
    query: "",
  });

  const registerLexiconState = useCallback((state: typeof lexiconStateRef.current) => {
    lexiconStateRef.current = state;
  }, []);

  const registerKnowledgeState = useCallback((state: typeof knowledgeStateRef.current) => {
    knowledgeStateRef.current = state;
  }, []);

  const registerHighlightsState = useCallback((state: typeof highlightsStateRef.current) => {
    highlightsStateRef.current = state;
  }, []);

  const registerExplorerState = useCallback((state: typeof explorerStateRef.current) => {
    explorerStateRef.current = state;
  }, []);

  const applyTab = useCallback(
    async (tab: ResearchTab) => {
      restoring.current = true;
      try {
        if (tab.kind !== "space") {
          await app.flushPendingNoteSave();
        }
        app.setCenterView(tab.kind);
        switch (tab.kind) {
          case "scripture": {
            const st = tab.scripture ?? { editionId: app.editionId, osisId: app.osisId, chapter: app.chapter };
            app.setEditionId(st.editionId);
            app.setOsisId(st.osisId);
            app.setChapter(st.chapter);
            await app.loadChapter(st.editionId, st.osisId, st.chapter);
            break;
          }
          case "search": {
            const st = tab.search;
            if (st) {
              app.setSearchQuery(st.query);
              app.setSearchTestament(st.testament);
              app.setSearchSort(st.sort);
              app.setSearchOffset(st.offset);
              if (st.editionId) app.setEditionId(st.editionId);
            }
            break;
          }
          case "space": {
            const st = tab.space;
            if (st?.spaceId) {
              await app.selectSpace(st.spaceId);
              if (st.itemFilter) app.setSpaceItemFilter(st.itemFilter);
              if (st.searchQuery) await app.runSpaceSearch(st.searchQuery);
              if (st.editingNoteId) await app.openNoteForEdit(st.editingNoteId);
            }
            break;
          }
          case "lexicon":
            if (tab.lexicon) lexiconStateRef.current = { ...tab.lexicon };
            break;
          case "knowledge":
            if (tab.knowledge) knowledgeStateRef.current = { ...tab.knowledge };
            break;
          case "highlights":
            if (tab.highlights) highlightsStateRef.current = { ...tab.highlights };
            break;
          case "explorer":
            if (tab.explorer) explorerStateRef.current = { ...tab.explorer };
            break;
          case "person":
          case "place":
          case "event":
          case "map":
            break;
        }
      } finally {
        restoring.current = false;
      }
    },
    [app],
  );

  const persistSession = useCallback((next: ResearchSessionV1) => {
    if (saveTimer.current) clearTimeout(saveTimer.current);
    saveTimer.current = setTimeout(() => {
      void api.settingsSet(RESEARCH_SESSION_KEY, JSON.stringify(next));
    }, 400);
  }, []);

  const commitSession = useCallback(
    (updater: (prev: ResearchSessionV1) => ResearchSessionV1) => {
      setSession((prev) => {
        const withCapture = { ...prev };
        if (activeTab && !restoring.current) {
          const captured = captureActiveTab();
          if (captured) {
            withCapture.tabs = prev.tabs.map((t) => (t.id === captured.id ? captured : t));
          }
        }
        const next = updater(withCapture);
        persistSession(next);
        return next;
      });
    },
    [activeTab, captureActiveTab, persistSession],
  );

  const switchToTab = useCallback(
    async (tabId: string) => {
      if (tabId === session.activeTabId) return;
      const tab = session.tabs.find((t) => t.id === tabId);
      if (!tab) return;
      commitSession((prev) => {
        const captured = captureActiveTab();
        const tabs = captured
          ? prev.tabs.map((t) => (t.id === captured.id ? captured : t))
          : prev.tabs;
        return { ...prev, tabs, activeTabId: tabId };
      });
      const fresh = session.tabs.find((t) => t.id === tabId) ?? tab;
      await applyTab(fresh);
    },
    [applyTab, captureActiveTab, commitSession, session.activeTabId, session.tabs],
  );

  const openOrActivate = useCallback(
    async (kind: ResearchTabKind, partial?: Partial<ResearchTab>) => {
      if (kind === "scripture" && partial?.scripture) {
        const active = session.tabs.find((t) => t.id === session.activeTabId);
        if (active?.kind === "scripture") {
          const updated: ResearchTab = { ...active, ...partial, scripture: partial.scripture };
          commitSession((prev) => {
            const captured = captureActiveTab();
            const merged = captured
              ? prev.tabs.map((t) => (t.id === captured.id ? captured : t))
              : prev.tabs;
            return {
              ...prev,
              tabs: merged.map((t) => (t.id === updated.id ? updated : t)),
              activeTabId: updated.id,
            };
          });
          await applyTab(updated);
          return updated.id;
        }
      }
      if (
        kind !== "space" &&
        kind !== "scripture" &&
        kind !== "person" &&
        kind !== "place" &&
        kind !== "event" &&
        kind !== "map"
      ) {
        const existing = session.tabs.find((t) => t.kind === kind);
        if (existing) {
          await switchToTab(existing.id);
          return existing.id;
        }
      }
      const tab = createTab(kind, partial);
      commitSession((prev) => {
        const captured = captureActiveTab();
        const tabs = captured
          ? [...prev.tabs.map((t) => (t.id === captured.id ? captured : t)), tab]
          : [...prev.tabs, tab];
        return { ...prev, tabs, activeTabId: tab.id };
      });
      await applyTab(tab);
      return tab.id;
    },
    [applyTab, captureActiveTab, commitSession, session.activeTabId, session.tabs, switchToTab],
  );

  const openScriptureRef = useCallback(
    async (ref: VerseRef) => {
      const editions = await api.editions();
      const installed = editions.map((e) => e.id);
      const unavailable = editionUnavailableMessage(ref.edition_id, installed);
      if (unavailable) {
        app.setToast({ kind: "message", text: unavailable, tone: "error" });
        return;
      }
      const scripture = scriptureTabStateFromRef(ref);
      await openOrActivate("scripture", { scripture });
      await app.navigateTo(ref.osis_id, ref.chapter, ref.verse, ref.edition_id);
    },
    [app, openOrActivate],
  );

  const openEntityTab = useCallback(
    async (kind: "person" | "place" | "event", entityId: string, title: string) => {
      const key = kind;
      const existing = session.tabs.find(
        (t) => t.kind === kind && t[key]?.entityId === entityId,
      );
      if (existing) {
        await switchToTab(existing.id);
        return existing.id;
      }
      const tab = createTab(kind, {
        title,
        [key]: { entityId, title },
      } as Partial<ResearchTab>);
      commitSession((prev) => {
        const captured = captureActiveTab();
        const tabs = captured
          ? [...prev.tabs.map((t) => (t.id === captured.id ? captured : t)), tab]
          : [...prev.tabs, tab];
        return { ...prev, tabs, activeTabId: tab.id };
      });
      await applyTab(tab);
      return tab.id;
    },
    [applyTab, captureActiveTab, commitSession, session.tabs, switchToTab],
  );

  const openPersonTab = useCallback(
    (entityId: string, title: string) => openEntityTab("person", entityId, title),
    [openEntityTab],
  );
  const openPlaceTab = useCallback(
    (entityId: string, title: string) => openEntityTab("place", entityId, title),
    [openEntityTab],
  );
  const openEventTab = useCallback(
    (entityId: string, title: string) => openEntityTab("event", entityId, title),
    [openEntityTab],
  );

  const openMapTab = useCallback(
    async (focusPlaceId: string | null) => {
      const existing = session.tabs.find((t) => t.kind === "map");
      if (existing) {
        commitSession((prev) => ({
          ...prev,
          tabs: prev.tabs.map((t) =>
            t.id === existing.id ? { ...t, map: { focusPlaceId } } : t,
          ),
          activeTabId: existing.id,
        }));
        await applyTab({ ...existing, map: { focusPlaceId } });
        return existing.id;
      }
      const tab = createTab("map", { map: { focusPlaceId } });
      commitSession((prev) => {
        const captured = captureActiveTab();
        const tabs = captured
          ? [...prev.tabs.map((t) => (t.id === captured.id ? captured : t)), tab]
          : [...prev.tabs, tab];
        return { ...prev, tabs, activeTabId: tab.id };
      });
      await applyTab(tab);
      return tab.id;
    },
    [applyTab, captureActiveTab, commitSession, session.tabs],
  );

  const openExplorerSubview = useCallback((subview: import("../types").ExplorerSubview) => {
    explorerStateRef.current = { ...explorerStateRef.current, subview };
  }, []);

  const openSpaceTab = useCallback(
    async (spaceId: string) => {
      const sp = app.spaces.find((s) => s.id === spaceId);
      const existing = session.tabs.find((t) => t.kind === "space" && t.space?.spaceId === spaceId);
      if (existing) {
        await switchToTab(existing.id);
        return existing.id;
      }
      const tab = createTab("space", {
        title: sp?.name ?? "Space",
        space: {
          spaceId,
          editingNoteId: null,
          itemFilter: "all",
          searchQuery: "",
        },
      });
      commitSession((prev) => {
        const captured = captureActiveTab();
        const tabs = captured
          ? [...prev.tabs.map((t) => (t.id === captured.id ? captured : t)), tab]
          : [...prev.tabs, tab];
        return { ...prev, tabs, activeTabId: tab.id };
      });
      await applyTab(tab);
      return tab.id;
    },
    [app.spaces, applyTab, captureActiveTab, commitSession, session.tabs, switchToTab],
  );

  const navigateCenter = useCallback(
    async (view: CenterView) => {
      if (!isResearchTabView(view)) {
        await app.flushPendingNoteSave();
        app.setCenterView(view);
        return;
      }
      await openOrActivate(view);
    },
    [app, openOrActivate],
  );

  const newTab = useCallback(async () => {
    const tab = createTab("scripture", {
      scripture: { editionId: app.editionId, osisId: app.osisId, chapter: app.chapter },
    });
    commitSession((prev) => {
      const captured = captureActiveTab();
      const tabs = captured
        ? [...prev.tabs.map((t) => (t.id === captured.id ? captured : t)), tab]
        : [...prev.tabs, tab];
      return { ...prev, tabs, activeTabId: tab.id };
    });
    await applyTab(tab);
  }, [app.chapter, app.editionId, app.osisId, applyTab, captureActiveTab, commitSession]);

  const closeActiveTab = useCallback(async () => {
    await app.flushPendingNoteSave();
    const captured = captureActiveTab();
    const base: ResearchSessionV1 = captured
      ? {
          ...session,
          tabs: session.tabs.map((t) => (t.id === captured.id ? captured : t)),
        }
      : session;
    const next = closeTabInSession(base, session.activeTabId);
    const nextTab = next.tabs.find((t) => t.id === next.activeTabId) ?? next.tabs[0];
    setSession(next);
    persistSession(next);
    if (nextTab) await applyTab(nextTab);
  }, [app, applyTab, captureActiveTab, persistSession, session]);

  const reopenLastClosed = useCallback(async () => {
    let revived: ResearchTab | null = null;
    commitSession((prev) => {
      const next = reopenClosedTab(prev);
      revived = next.tabs.find((t) => t.id === next.activeTabId) ?? null;
      return next;
    });
    if (revived) await applyTab(revived);
  }, [applyTab, commitSession]);

  const moveTab = useCallback(
    (from: number, to: number) => {
      commitSession((prev) => reorderTabs(prev, from, to));
    },
    [commitSession],
  );

  const navigateVfUri = useCallback(
    async (raw: string) => {
      await navigateVfUriImpl(raw, app, api, {
        openSpaceTab,
        openOrActivate,
        openPersonTab,
        openPlaceTab,
        openEventTab,
      });
    },
    [app, openEventTab, openOrActivate, openPersonTab, openPlaceTab, openSpaceTab],
  );

  useEffect(() => {
    if (app.loading || hydrated.current) return;
    hydrated.current = true;
    void (async () => {
      const raw = await api.settingsGet(RESEARCH_SESSION_KEY);
      const parsed = parseResearchSession(raw);
      if (!parsed) return;
      setSession(parsed);
      const tab = parsed.tabs.find((t) => t.id === parsed.activeTabId) ?? parsed.tabs[0];
      await applyTab(tab);
    })();
  }, [app.loading, applyTab]);

  useEffect(() => {
    const onKey = (ev: KeyboardEvent) => {
      if (!(ev.metaKey || ev.ctrlKey)) {
        if (ev.altKey && /^[1-9]$/.test(ev.key)) {
          const idx = Number(ev.key) - 1;
          const tab = session.tabs[idx];
          if (tab) void switchToTab(tab.id);
        }
        return;
      }
      const k = ev.key.toLowerCase();
      if (k === "t" && ev.shiftKey) {
        ev.preventDefault();
        void reopenLastClosed();
        return;
      }
      if (k === "t") {
        ev.preventDefault();
        void newTab();
        return;
      }
      if (k === "w") {
        ev.preventDefault();
        void closeActiveTab();
        return;
      }
      if (k === "k") {
        ev.preventDefault();
        app.searchRef.current?.focus();
        void openOrActivate("search");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [app.searchRef, closeActiveTab, newTab, openOrActivate, reopenLastClosed, session.tabs, switchToTab]);

  return {
    tabs: session.tabs,
    activeTabId: session.activeTabId,
    activeTab,
    switchToTab,
    openOrActivate,
    openSpaceTab,
    navigateCenter,
    newTab,
    closeActiveTab,
    reopenLastClosed,
    moveTab,
    registerLexiconState,
    registerKnowledgeState,
    registerHighlightsState,
    registerExplorerState,
    openPersonTab,
    openPlaceTab,
    openEventTab,
    openMapTab,
    openExplorerSubview,
    navigateVfUri,
    openScriptureRef,
    lexiconStateRef,
    knowledgeStateRef,
    highlightsStateRef,
    explorerStateRef,
  };
}

async function navigateVfUriImpl(
  raw: string,
  app: App,
  apiClient: typeof api,
  tabs: {
    openSpaceTab: (id: string) => Promise<string>;
    openOrActivate: (kind: ResearchTabKind, partial?: Partial<ResearchTab>) => Promise<string>;
    openPersonTab: (id: string, title: string) => Promise<string>;
    openPlaceTab: (id: string, title: string) => Promise<string>;
    openEventTab: (id: string, title: string) => Promise<string>;
  },
) {
  const { parseVfUri } = await import("../lib/vfUri");
  const target = parseVfUri(raw);
  if (!target) return;
  switch (target.kind) {
    case "space":
      await tabs.openSpaceTab(target.spaceId);
      break;
    case "item": {
      const spaces = app.spaces;
      for (const sp of spaces) {
        const items = await apiClient.spacesItems(sp.id);
        const item = items.find((i) => i.id === target.itemId);
        if (item) {
          await tabs.openSpaceTab(sp.id);
          if (item.item_kind === "note") await app.openNoteForEdit(item.id);
          else app.setInspector({ type: "item", item });
          return;
        }
      }
      break;
    }
    case "person":
      await tabs.openPersonTab(target.entityId, "Person");
      break;
    case "place":
      await tabs.openPlaceTab(target.entityId, "Place");
      break;
    case "event":
      await tabs.openEventTab(target.entityId, "Event");
      break;
    case "scripture": {
      const editions = await apiClient.editions();
      const unavailable = editionUnavailableMessage(
        target.editionId,
        editions.map((e) => e.id),
      );
      if (unavailable) {
        app.setToast({ kind: "message", text: unavailable, tone: "error" });
        break;
      }
      await tabs.openOrActivate("scripture", {
        scripture: {
          editionId: target.editionId,
          osisId: target.osisId,
          chapter: target.chapter,
        },
      });
      await app.navigateTo(target.osisId, target.chapter, target.verse, target.editionId);
      break;
    }
    case "highlight":
    case "doc":
      await tabs.openOrActivate("knowledge");
      break;
  }
}

export type ResearchTabsApi = ReturnType<typeof useResearchTabs>;