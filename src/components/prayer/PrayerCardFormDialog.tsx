import { X } from "lucide-react";
import { useCallback, useEffect, useId, useRef, useState } from "react";
import { api } from "../../api/client";
import {
  PRAYER_CARD_COLORS,
  PRAYER_THEME_SUGGESTIONS,
  isBuiltinPrayerTheme,
  themeNameConflict,
} from "../../lib/prayerJournalUi";
import type { PrayerCardSummary, PrayerCustomTheme } from "../../types";
import { Button, Input, Textarea } from "../ui";
import { PrayerManageThemesDialog } from "./PrayerManageThemesDialog";

export function PrayerCardFormDialog({
  open,
  card,
  onClose,
  onSaved,
}: {
  open: boolean;
  card: PrayerCardSummary | null;
  onClose: () => void;
  onSaved: (saved: PrayerCardSummary) => void | Promise<void>;
}) {
  const titleId = useId();
  const panelRef = useRef<HTMLDivElement>(null);
  const [title, setTitle] = useState("");
  const [purpose, setPurpose] = useState("");
  const [theme, setTheme] = useState("");
  const [color, setColor] = useState<string>(PRAYER_CARD_COLORS[0]);
  const [country, setCountry] = useState("");
  const [city, setCity] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [customThemes, setCustomThemes] = useState<PrayerCustomTheme[]>([]);
  const [manageOpen, setManageOpen] = useState(false);

  const loadThemes = useCallback(async () => {
    try {
      setCustomThemes(await api.prayerCustomThemesList());
    } catch {
      setCustomThemes([]);
    }
  }, []);

  useEffect(() => {
    if (!open) return;
    setTitle(card?.title ?? "");
    setPurpose(card?.purpose ?? "");
    setTheme(card?.theme ?? "");
    setColor(card?.color ?? PRAYER_CARD_COLORS[0]);
    setCountry(card?.country ?? "");
    setCity(card?.city ?? "");
    setError(null);
    setBusy(false);
    void loadThemes();
  }, [open, card, loadThemes]);

  const pickTheme = (name: string, defaultColor?: string | null) => {
    setTheme(name);
    if (defaultColor) setColor(defaultColor);
  };

  const saveThemeToCatalog = async () => {
    const conflict = themeNameConflict(theme, customThemes);
    if (conflict) {
      setError(conflict);
      return;
    }
    if (isBuiltinPrayerTheme(theme)) return;
    setError(null);
    try {
      await api.prayerCustomThemeCreate(theme.trim(), color);
      await loadThemes();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const themeInCatalog = customThemes.some(
    (t) => t.name.toLowerCase() === theme.trim().toLowerCase(),
  );
  const canSaveTheme =
    theme.trim() && !isBuiltinPrayerTheme(theme) && !themeInCatalog;

  const save = useCallback(async () => {
    if (!title.trim()) return;
    setBusy(true);
    setError(null);
    try {
      const payload = {
        title: title.trim(),
        purpose: purpose.trim(),
        theme: theme.trim(),
        color,
        country: country.trim() || undefined,
        city: city.trim() || undefined,
      };
      const saved = card
        ? await api.prayerCardUpdate({ cardId: card.id, ...payload })
        : await api.prayerCardCreate(payload);
      await onSaved(saved);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  }, [card, city, color, country, onSaved, purpose, theme, title]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose, open]);

  useEffect(() => {
    if (open) panelRef.current?.focus();
  }, [open]);

  if (!open) return null;

  return (
    <>
      <div className="vf-modal-backdrop prayer-modal-backdrop" role="presentation" onClick={onClose}>
        <div
          ref={panelRef}
          className="vf-modal-card vf-modal-card--wide prayer-form-dialog"
          role="dialog"
          aria-modal
          aria-labelledby={titleId}
          tabIndex={-1}
          onClick={(e) => e.stopPropagation()}
        >
          <header className="vf-modal-card__header prayer-form-dialog__header">
            <h2 id={titleId} className="vf-modal-card__title">
              {card ? "Edit prayer card" : "New prayer card"}
            </h2>
            <Button variant="ghost" size="icon" aria-label="Close" onClick={onClose}>
              <X size={18} />
            </Button>
          </header>
          <div className="vf-modal-card__body">
            {error ? (
              <p className="prayer-workspace__error" role="alert">
                {error}
              </p>
            ) : null}
            <label className="vf-label">
              Title
              <Input value={title} onChange={(e) => setTitle(e.target.value)} autoFocus required />
            </label>
            <label className="vf-label">
              Short purpose
              <Textarea value={purpose} onChange={(e) => setPurpose(e.target.value)} rows={2} />
            </label>
            <fieldset className="prayer-form-fieldset">
              <legend className="vf-label">Theme</legend>
              <div className="prayer-theme-chips">
                {PRAYER_THEME_SUGGESTIONS.map((t) => (
                  <button
                    key={t}
                    type="button"
                    className={`vf-chip prayer-theme-chip${theme === t ? " prayer-theme-chip--on" : ""}`}
                    onClick={() => pickTheme(t)}
                  >
                    {t}
                  </button>
                ))}
                {customThemes.map((t) => (
                  <button
                    key={t.id}
                    type="button"
                    className={`vf-chip prayer-theme-chip${theme === t.name ? " prayer-theme-chip--on" : ""}`}
                    onClick={() => pickTheme(t.name, t.default_color)}
                  >
                    {t.name}
                  </button>
                ))}
              </div>
              <Input
                value={theme}
                onChange={(e) => setTheme(e.target.value)}
                placeholder="Custom theme"
                aria-label="Custom theme"
              />
              <div className="prayer-theme-actions">
                {canSaveTheme ? (
                  <Button size="sm" onClick={() => void saveThemeToCatalog()}>
                    Save to my themes
                  </Button>
                ) : null}
                <Button variant="ghost" size="sm" onClick={() => setManageOpen(true)}>
                  Manage themes…
                </Button>
              </div>
            </fieldset>
            <fieldset className="prayer-form-fieldset">
              <legend className="vf-label">Accent color</legend>
              <div className="prayer-color-pick">
                {PRAYER_CARD_COLORS.map((c) => (
                  <button
                    key={c}
                    type="button"
                    className={`prayer-color-swatch${c === color ? " prayer-color-swatch--on" : ""}`}
                    style={{ background: c }}
                    aria-label={`Color ${c}`}
                    aria-pressed={c === color}
                    onClick={() => setColor(c)}
                  />
                ))}
              </div>
            </fieldset>
            <fieldset className="prayer-form-fieldset">
              <legend className="vf-label">Location (optional)</legend>
              <div className="prayer-card-dialog__row">
                <label className="vf-label">
                  Country
                  <Input value={country} onChange={(e) => setCountry(e.target.value)} />
                </label>
                <label className="vf-label">
                  City
                  <Input value={city} onChange={(e) => setCity(e.target.value)} />
                </label>
              </div>
            </fieldset>
          </div>
          <footer className="vf-modal-card__footer">
            <Button variant="ghost" onClick={onClose} disabled={busy}>
              Cancel
            </Button>
            <Button variant="primary" onClick={() => void save()} disabled={busy || !title.trim()}>
              {card ? "Save changes" : "Create card"}
            </Button>
          </footer>
        </div>
      </div>
      <PrayerManageThemesDialog
        open={manageOpen}
        onClose={() => setManageOpen(false)}
        onChanged={loadThemes}
      />
    </>
  );
}