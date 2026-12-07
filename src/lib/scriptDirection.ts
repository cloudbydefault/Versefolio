/** Layout-only script direction hint (no corpus language data required). */
export function detectScriptDirection(text: string): "rtl" | "ltr" {
  for (const char of text) {
    const cp = char.codePointAt(0) ?? 0;
    if (
      (cp >= 0x0590 && cp <= 0x08ff) ||
      (cp >= 0xfb1d && cp <= 0xfdff) ||
      (cp >= 0xfe70 && cp <= 0xfeff)
    ) {
      return "rtl";
    }
    if ((cp >= 0x0370 && cp <= 0x03ff) || (cp >= 0x1f00 && cp <= 0x1fff)) {
      return "ltr";
    }
  }
  return "ltr";
}