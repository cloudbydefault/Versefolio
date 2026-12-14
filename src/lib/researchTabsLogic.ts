import type {
  CenterView,
  ResearchSessionV1,
  ResearchTab,
  ResearchTabKind,
} from "../types";

export const RESEARCH_SESSION_KEY = "research_session_v1";

export const TAB_KIND_VIEWS: ResearchTabKind[] = [
  "scripture",
  "search",
  "lexicon",
  "space",
  "knowledge",
  "highlights",
  "explorer",
  "person",
  "place",
  "event",
  "map",
];

export function isResearchTabView(view: CenterView): view is ResearchTabKind {
  return (TAB_KIND_VIEWS as string[]).includes(view);
}

export function createTabId(): string {
  return `tab-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
}

export function defaultTabTitle(kind: ResearchTabKind): string {
  switch (kind) {
    case "scripture":
      return "Scripture";
    case "search":
      return "Search";
    case "lexicon":
      return "Lexicon";
    case "space":
      return "Space";
    case "knowledge":
      return "Knowledge";
    case "highlights":
      return "Highlights";
    case "explorer":
      return "Bible Explorer";
    case "person":
      return "Person";
    case "place":
      return "Place";
    case "event":
      return "Event";
    case "map":
      return "Map";
  }
}

export function createTab(kind: ResearchTabKind, partial?: Partial<ResearchTab>): ResearchTab {
  const id = partial?.id ?? createTabId();
  return {
    id,
    kind,
    title: partial?.title ?? defaultTabTitle(kind),
    scripture: partial?.scripture,
    search: partial?.search,
    lexicon: partial?.lexicon,
    space: partial?.space,
    knowledge: partial?.knowledge,
    highlights: partial?.highlights,
    explorer: partial?.explorer,
    person: partial?.person,
    place: partial?.place,
    event: partial?.event,
    map: partial?.map,
  };
}

export function defaultSession(): ResearchSessionV1 {
  const tab = createTab("scripture", {
    scripture: { editionId: "BSB", osisId: "John", chapter: 3 },
  });
  return { version: 1, tabs: [tab], activeTabId: tab.id, closedTabs: [] };
}

export function parseResearchSession(raw: string | null): ResearchSessionV1 | null {
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as ResearchSessionV1;
    if (parsed.version !== 1 || !Array.isArray(parsed.tabs) || !parsed.activeTabId) {
      return null;
    }
    if (parsed.tabs.length === 0) return null;
    const activeOk = parsed.tabs.some((t) => t.id === parsed.activeTabId);
    if (!activeOk) parsed.activeTabId = parsed.tabs[0].id;
    parsed.closedTabs = Array.isArray(parsed.closedTabs) ? parsed.closedTabs.slice(0, 12) : [];
    return parsed;
  } catch {
    return null;
  }
}

export function closeTabInSession(
  session: ResearchSessionV1,
  tabId: string,
): ResearchSessionV1 {
  const idx = session.tabs.findIndex((t) => t.id === tabId);
  if (idx < 0) return session;
  const closing = session.tabs[idx];
  const tabs = session.tabs.filter((t) => t.id !== tabId);
  const closedTabs = [closing, ...session.closedTabs].slice(0, 12);
  if (tabs.length === 0) {
    const fresh = createTab("scripture");
    return { ...session, tabs: [fresh], activeTabId: fresh.id, closedTabs };
  }
  let activeTabId = session.activeTabId;
  if (activeTabId === tabId) {
    const next = tabs[Math.min(idx, tabs.length - 1)];
    activeTabId = next.id;
  }
  return { ...session, tabs, activeTabId, closedTabs };
}

export function reopenClosedTab(session: ResearchSessionV1): ResearchSessionV1 {
  if (session.closedTabs.length === 0) return session;
  const [tab, ...rest] = session.closedTabs;
  const tabs = [...session.tabs, tab];
  return { ...session, tabs, activeTabId: tab.id, closedTabs: rest };
}

export function reorderTabs(session: ResearchSessionV1, from: number, to: number): ResearchSessionV1 {
  if (from === to || from < 0 || to < 0 || from >= session.tabs.length || to >= session.tabs.length) {
    return session;
  }
  const tabs = [...session.tabs];
  const [item] = tabs.splice(from, 1);
  tabs.splice(to, 0, item);
  return { ...session, tabs };
}

export function findTabForKind(session: ResearchSessionV1, kind: ResearchTabKind): ResearchTab | undefined {
  return session.tabs.find((t) => t.kind === kind);
}