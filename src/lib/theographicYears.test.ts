import { describe, expect, it } from "vitest";
import { formatTheographicYear, formatTheographicYearRange } from "./theographicYears";

describe("theographicYears", () => {
  it("formats BCE and CE", () => {
    expect(formatTheographicYear(-1699)).toBe("1699 BCE");
    expect(formatTheographicYear(65)).toBe("65 CE");
    expect(formatTheographicYear(null)).toBe("Unknown");
  });

  it("formats life ranges with unknown birth", () => {
    expect(formatTheographicYearRange(null, -1699)).toBe("Unknown – 1699 BCE");
  });
});