import { describe, expect, it } from "vitest";
import { noteContentSnapshot, shouldSkipNoteSave } from "./noteEditorSave";

describe("noteEditorSave", () => {
  it("detects unchanged content", () => {
    const saved = noteContentSnapshot({ title: "Prayer", body_markdown: "text" });
    expect(shouldSkipNoteSave({ title: "Prayer", body: "text" }, saved)).toBe(true);
  });

  it("requires save when body changed", () => {
    const saved = noteContentSnapshot({ title: "Prayer", body_markdown: "" });
    expect(shouldSkipNoteSave({ title: "Prayer", body: "new" }, saved)).toBe(false);
  });
});