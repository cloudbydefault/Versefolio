import { describe, expect, it } from "vitest";
import { plainTextFromSourceMarkdown } from "./sourceMarkdown";

describe("sourceMarkdown", () => {
  it("unwraps theographic scripture links", () => {
    const raw =
      "See [Gen. 37:17](/gen#Gen.37.17) and [Ex. 6:20](/exod#Exod.6.20) for context.";
    const plain = plainTextFromSourceMarkdown(raw);
    expect(plain).toContain("Gen. 37:17");
    expect(plain).toContain("6:20");
    expect(plain).not.toContain("[");
    expect(plain).not.toContain("/gen#");
  });
});