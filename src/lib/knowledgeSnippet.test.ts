import { describe, expect, it } from "vitest";
import { formatKnowledgeSnippet, stripFtsHighlightMarkers } from "./knowledgeSnippet";

describe("knowledgeSnippet", () => {
  it("removes FTS highlight wrappers", () => {
    expect(stripFtsHighlightMarkers("faith <hope> love")).toBe("faith hope love");
  });

  it("strips markdown and vf links for previews", () => {
    const s = formatKnowledgeSnippet("# Heading\n[Romans](vf:scripture/BSB/Rom/8/31) **bold**");
    expect(s).not.toContain("vf:");
    expect(s).not.toContain("#");
    expect(s).toContain("Romans");
    expect(s).toContain("bold");
  });
});