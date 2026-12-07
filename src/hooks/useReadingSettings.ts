import { useEffect, useState } from "react";

export interface ReadingSettings {
  fontSize: number;
  lineHeight: number;
  verseSpacing: number;
  maxWidth: number;
}

export const DEFAULT: ReadingSettings = {
  fontSize: 18,
  lineHeight: 1.7,
  verseSpacing: 0.5,
  maxWidth: 72,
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