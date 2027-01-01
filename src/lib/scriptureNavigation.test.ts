import { describe, expect, it } from "vitest";
import type { VerseRef } from "../types";
import {
  editionUnavailableMessage,
  primaryRefForPassageGroup,
  scriptureNavigationPlan,
  vfScriptureUri,
} from "./scriptureNavigation";

const INSTALLED = ["BSB", "LSG1910"] as const;

function ref(partial: Partial<VerseRef> & Pick<VerseRef, "edition_id" | "osis_id" | "chapter" | "verse">): VerseRef {
  return partial;
}

describe("scriptureNavigationPlan", () => {
  it("plans BSB → LSG1910 navigation with explicit edition", () => {
    const plan = scriptureNavigationPlan(ref({ edition_id: "LSG1910", osis_id: "John", chapter: 3, verse: 16 }), INSTALLED);
    expect(plan.ok).toBe(true);
    if (!plan.ok) return;
    expect(plan.tabScripture).toEqual({ editionId: "LSG1910", osisId: "John", chapter: 3 });
    expect(plan.navigate.editionId).toBe("LSG1910");
  });

  it("plans LSG1910 → BSB navigation", () => {
    const plan = scriptureNavigationPlan(ref({ edition_id: "BSB", osis_id: "John", chapter: 3, verse: 16 }), INSTALLED);
    expect(plan.ok).toBe(true);
    if (!plan.ok) return;
    expect(plan.navigate.editionId).toBe("BSB");
  });

  it("rejects unavailable editions", () => {
    const plan = scriptureNavigationPlan(
      ref({ edition_id: "KJV", osis_id: "John", chapter: 3, verse: 16 }),
      INSTALLED,
    );
    expect(plan.ok).toBe(false);
    if (plan.ok) return;
    expect(plan.error).toMatch(/not installed/i);
  });

  it("supports mixed-edition journal entry refs independently", () => {
    const lsg = scriptureNavigationPlan(ref({ edition_id: "LSG1910", osis_id: "John", chapter: 3, verse: 16 }), INSTALLED);
    const bsb = scriptureNavigationPlan(ref({ edition_id: "BSB", osis_id: "Rom", chapter: 8, verse: 28 }), INSTALLED);
    expect(lsg.ok && bsb.ok).toBe(true);
    if (!lsg.ok || !bsb.ok) return;
    expect(lsg.navigate.editionId).not.toBe(bsb.navigate.editionId);
  });
});

describe("vfScriptureUri", () => {
  it("embeds edition in scripture vf links", () => {
    expect(vfScriptureUri(ref({ edition_id: "LSG1910", osis_id: "John", chapter: 3, verse: 16 }))).toBe(
      "vf:scripture/LSG1910/John/3/16",
    );
  });
});

describe("primaryRefForPassageGroup", () => {
  it("anchors ranges on the lowest verse", () => {
    const refs = [
      ref({ edition_id: "BSB", osis_id: "Rom", chapter: 8, verse: 30 }),
      ref({ edition_id: "BSB", osis_id: "Rom", chapter: 8, verse: 28 }),
      ref({ edition_id: "BSB", osis_id: "Rom", chapter: 8, verse: 29 }),
    ];
    expect(primaryRefForPassageGroup(refs)?.verse).toBe(28);
  });
});

describe("editionUnavailableMessage", () => {
  it("returns null for installed editions", () => {
    expect(editionUnavailableMessage("BSB", INSTALLED)).toBeNull();
  });
});