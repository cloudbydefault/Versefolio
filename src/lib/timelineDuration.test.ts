import { describe, expect, it } from "vitest";
import { formatTimelineDuration } from "./timelineDuration";

describe("formatTimelineDuration", () => {
  it("formats Theographic unit suffixes", () => {
    expect(formatTimelineDuration("7D")).toBe("7 days");
    expect(formatTimelineDuration("1D")).toBe("1 day");
    expect(formatTimelineDuration("930Y")).toBe("930 years");
    expect(formatTimelineDuration("3M")).toBe("3 months");
  });

  it("returns unknown strings unchanged", () => {
    expect(formatTimelineDuration("lifetime")).toBe("lifetime");
  });
});