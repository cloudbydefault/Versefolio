import { useEffect, useState } from "react";
import type { ReadingMode } from "../types";

export interface ReadingSettings {
  fontSize: number;
  lineHeight: number;
  verseSpacing: number;
  maxWidth: number;
  readingMode: ReadingMode;
  olFontSize: number;
  /** Show inline Strong numbers in Strong's reading mode */
  showStrongNumbers: boolean;
}

export const DEFAULT: ReadingSettings = {
  fontSize: 18,
  lineHeight: 1.7,
  verseSpacing: 0.5,
  maxWidth: 78,
  readingMode: "translation",
  olFontSize: 20,
  showStrongNumbers: true,
};

const KEY = "vf-reading-settings";

export function useReadingSettings() {
  const [settings, setSettings] = useState<ReadingSettings>(() => {
    try {
      const raw = localStorage.getItem(KEY);
      return raw ? { ...DEFAULT, ...JSON.parse(raw) } : DEFAULT;
    } catch {
      return DEFAULT;
    }
  });

  useEffect(() => {
    localStorage.setItem(KEY, JSON.stringify(settings));
  }, [settings]);

  return { settings, setSettings };
}