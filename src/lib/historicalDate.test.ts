import { describe, expect, it } from "vitest";
import { formatAstronomicalYear, formatAstronomicalYearRange } from "./historicalDate";

describe("historicalDate (ISO astronomical)", () => {
  it("formats anchor years", () => {
    expect(formatAstronomicalYear(-4003)).toBe("4004 BCE");
    expect(formatAstronomicalYear(-1)).toBe("2 BCE");
    expect(formatAstronomicalYear(0)).toBe("1 BCE");
    expect(formatAstronomicalYear(1)).toBe("1 CE");
    expect(formatAstronomicalYear(30)).toBe("30 CE");
    expect(formatAstronomicalYear(-1699)).toBe("1700 BCE");
  });

  it("formats life ranges with unknown birth", () => {
    expect(formatAstronomicalYearRange(null, -1699)).toBe("Unknown – 1700 BCE");
  });
});