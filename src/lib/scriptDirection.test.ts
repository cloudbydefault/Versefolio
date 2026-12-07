import { describe, expect, it } from "vitest";
import { detectScriptDirection } from "./scriptDirection";

describe("detectScriptDirection", () => {
  it("detects Hebrew as RTL", () => {
    expect(detectScriptDirection("בְּרֵאשִׁית")).toBe("rtl");
  });

  it("defaults Latin to LTR", () => {
    expect(detectScriptDirection("In the beginning")).toBe("ltr");
  });
});