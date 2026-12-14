import { SlidersHorizontal } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { ReadingSettings } from "../../hooks/useReadingSettings";
import { Button, Label, Select } from "../ui";

export function ReadingSettingsPopover({
  settings,
  setSettings,
  strongsAvailable,
  editionIsLsg,
}: {
  settings: ReadingSettings;
  setSettings: (s: ReadingSettings) => void;
  strongsAvailable: boolean;
  editionIsLsg: boolean;
}) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const [panelStyle, setPanelStyle] = useState<React.CSSProperties>({});

  useLayoutEffect(() => {
    if (!open) return;
    const root = rootRef.current;
    const panel = panelRef.current;
    const trigger = root?.querySelector("button");
    if (!root || !panel || !trigger) return;
    const margin = 8;
    const tr = trigger.getBoundingClientRect();
    const pw = panel.offsetWidth;
    const ph = panel.offsetHeight;
    let left = tr.left;
    if (left + pw > window.innerWidth - margin) {
      left = Math.max(margin, window.innerWidth - margin - pw);
    }
    let top = tr.bottom + 6;
    if (top + ph > window.innerHeight - margin) {
      top = Math.max(margin, tr.top - ph - 6);
    }
    setPanelStyle({ position: "fixed", top, left, zIndex: 200, visibility: "visible" });
  }, [open, settings]);

  useEffect(() => {
    if (!open) return;
    const onDoc = (e: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", onDoc);
    return () => document.removeEventListener("mousedown", onDoc);
  }, [open]);

  return (
    <div className="reading-settings-popover" ref={rootRef}>
      <Button
        variant="ghost"
        size="sm"
        aria-expanded={open}
        aria-haspopup="dialog"
        onClick={() => setOpen((v) => !v)}
      >
        <SlidersHorizontal size={14} />
        Reading
      </Button>
      {open && (
        <div
          ref={panelRef}
          className="reading-settings-popover__panel"
          role="dialog"
          aria-label="Reading settings"
          style={{ ...panelStyle, visibility: panelStyle.visibility ?? "hidden" }}
        >
          <div className="reading-settings-popover__row">
            <Label>Font ({settings.fontSize}px)</Label>
            <input
              className="vf-range"
              type="range"
              min={15}
              max={24}
              value={settings.fontSize}
              onChange={(e) => setSettings({ ...settings, fontSize: Number(e.target.value) })}
            />
          </div>
          <div className="reading-settings-popover__row">
            <Label>Line height ({settings.lineHeight.toFixed(2)})</Label>
            <input
              className="vf-range"
              type="range"
              min={150}
              max={220}
              value={settings.lineHeight * 100}
              onChange={(e) =>
                setSettings({ ...settings, lineHeight: Number(e.target.value) / 100 })
              }
            />
          </div>
          <div className="reading-settings-popover__row">
            <Label>Verse spacing ({settings.verseSpacing.toFixed(1)}em)</Label>
            <input
              className="vf-range"
              type="range"
              min={0}
              max={12}
              value={settings.verseSpacing * 10}
              onChange={(e) =>
                setSettings({ ...settings, verseSpacing: Number(e.target.value) / 10 })
              }
            />
          </div>
          <div className="reading-settings-popover__row">
            <Label>Width ({settings.maxWidth}ch)</Label>
            <input
              className="vf-range"
              type="range"
              min={52}
              max={88}
              value={settings.maxWidth}
              onChange={(e) => setSettings({ ...settings, maxWidth: Number(e.target.value) })}
            />
          </div>
          <div className="reading-settings-popover__row">
            <Label>Original size ({settings.olFontSize}px)</Label>
            <input
              className="vf-range"
              type="range"
              min={16}
              max={28}
              value={settings.olFontSize}
              onChange={(e) => setSettings({ ...settings, olFontSize: Number(e.target.value) })}
            />
          </div>
          <div className="reading-settings-popover__row">
            <Label htmlFor="reading-mode-popover">Mode</Label>
            <Select
              id="reading-mode-popover"
              aria-label="Reading mode"
              value={settings.readingMode}
              onChange={(e) =>
                setSettings({
                  ...settings,
                  readingMode: e.target.value as typeof settings.readingMode,
                })
              }
            >
              <option value="translation">Translation</option>
              <option value="original">Original</option>
              <option value="parallel">Parallel</option>
              <option value="interlinear">Interlinear</option>
              <option
                value="strongs"
                disabled={!strongsAvailable || !editionIsLsg}
              >
                Strong&apos;s (LSG)
              </option>
            </Select>
          </div>
          {settings.readingMode === "strongs" && (
            <label className="vf-inline-check">
              <input
                type="checkbox"
                checked={settings.showStrongNumbers}
                onChange={(e) =>
                  setSettings({ ...settings, showStrongNumbers: e.target.checked })
                }
              />
              Show Strong numbers
            </label>
          )}
        </div>
      )}
    </div>
  );
}