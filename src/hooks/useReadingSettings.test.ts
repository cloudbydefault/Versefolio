import { describe, expect, it } from "vitest";
import { DEFAULT } from "./useReadingSettings";

describe("reading settings defaults", () => {
  it("uses comfortable scripture defaults", () => {
    expect(DEFAULT.fontSize).toBeGreaterThanOrEqual(16);
    expect(DEFAULT.maxWidth).toBeGreaterThan(36);
    expect(DEFAULT.lineHeight).toBeGreaterThan(1.4);
  });
});