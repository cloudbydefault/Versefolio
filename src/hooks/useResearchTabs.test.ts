import { describe, expect, it } from "vitest";
import {
  closeTabInSession,
  createTab,
  defaultSession,
  parseResearchSession,
  reopenClosedTab,
  reorderTabs,
} from "../lib/researchTabsLogic";

describe("research tabs session logic", () => {
  it("parses valid session v1", () => {
    const base = defaultSession();
    const raw = JSON.stringify(base);
    const parsed = parseResearchSession(raw);
    expect(parsed?.version).toBe(1);
    expect(parsed?.tabs.length).toBe(1);
    expect(parsed?.activeTabId).toBe(base.activeTabId);
  });

  it("closes tab and activates neighbor", () => {
    const a = createTab("scripture");
    const b = createTab("search");
    const session = {
      version: 1 as const,
      tabs: [a, b],
      activeTabId: a.id,
      closedTabs: [],
    };
    const next = closeTabInSession(session, a.id);
    expect(next.tabs.map((t) => t.id)).toEqual([b.id]);
    expect(next.activeTabId).toBe(b.id);
    expect(next.closedTabs[0]?.id).toBe(a.id);
  });

  it("reopens last closed tab", () => {
    const a = createTab("scripture");
    const closed = createTab("lexicon");
    const session = {
      version: 1 as const,
      tabs: [a],
      activeTabId: a.id,
      closedTabs: [closed],
    };
    const next = reopenClosedTab(session);
    expect(next.tabs.length).toBe(2);
    expect(next.activeTabId).toBe(closed.id);
    expect(next.closedTabs.length).toBe(0);
  });

  it("reorders tabs", () => {
    const a = createTab("scripture");
    const b = createTab("search");
    const c = createTab("knowledge");
    const session = {
      version: 1 as const,
      tabs: [a, b, c],
      activeTabId: b.id,
      closedTabs: [],
    };
    const next = reorderTabs(session, 2, 0);
    expect(next.tabs.map((t) => t.id)).toEqual([c.id, a.id, b.id]);
  });
});