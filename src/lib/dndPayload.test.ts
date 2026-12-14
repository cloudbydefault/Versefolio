import { describe, expect, it } from "vitest";
import { readDndPayload } from "./dndPayload";

describe("readDndPayload", () => {
  it("parses unified payload", () => {
    const dt = {
      types: ["application/vnd.versefolio.dnd+json"],
      getData: (t: string) =>
        t === "application/vnd.versefolio.dnd+json"
          ? JSON.stringify({ kind: "verses", refs: [{ edition_id: "BSB", osis_id: "John", chapter: 3, verse: 16 }] })
          : "",
    } as unknown as DataTransfer;
    const p = readDndPayload(dt);
    expect(p?.kind).toBe("verses");
  });
});