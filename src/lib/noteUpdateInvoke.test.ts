import { describe, expect, it } from "vitest";

/** Documents the Tauri `spaces_note_update` argument shape (camelCase itemId). */
describe("spaces_note_update invoke payload", () => {
  it("uses itemId and bodyMarkdown keys", () => {
    const itemId = "si-abc";
    const payload = {
      itemId,
      title: "My note",
      bodyMarkdown: "Body text",
      refs: null,
    };
    expect(payload.itemId).toBe(itemId);
    expect(payload.bodyMarkdown).toContain("Body");
  });
});