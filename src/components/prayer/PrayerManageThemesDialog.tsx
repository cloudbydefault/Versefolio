import { X } from "lucide-react";
import { useCallback, useEffect, useId, useState } from "react";
import { api } from "../../api/client";
import {
  PRAYER_CARD_COLORS,
  isBuiltinPrayerTheme,
  themeNameConflict,
} from "../../lib/prayerJournalUi";
import type { PrayerCustomTheme } from "../../types";
import { Button, Input } from "../ui";

export function PrayerManageThemesDialog({
  open,
  onClose,
  onChanged,
}: {
  open: boolean;
  onClose: () => void;
  onChanged: () => void | Promise<void>;
}) {
  const titleId = useId();
  const [themes, setThemes] = useState<PrayerCustomTheme[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [newName, setNewName] = useState("");
  const [newColor, setNewColor] = useState<string | undefined>();
  const [deleteTarget, setDeleteTarget] = useState<PrayerCustomTheme | null>(null);
  const [deleteUsage, setDeleteUsage] = useState(0);
  const [reassignTo, setReassignTo] = useState("");
  const [clearAssoc, setClearAssoc] = useState(false);

  const reload = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      setThemes(await api.prayerCustomThemesList());
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (!open) return;
    void reload();
    setNewName("");
    setNewColor(undefined);
    setDeleteTarget(null);
  }, [open, reload]);

  const createTheme = async () => {
    const conflict = themeNameConflict(newName, themes);
    if (conflict) {
      setError(conflict);
      return;
    }
    setError(null);
    try {
      await api.prayerCustomThemeCreate(newName, newColor);
      setNewName("");
      setNewColor(undefined);
      await reload();
      await onChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const rename = async (theme: PrayerCustomTheme, name: string) => {
    const conflict = themeNameConflict(name, themes, theme.name);
    if (conflict) {
      setError(conflict);
      return;
    }
    setError(null);
    try {
      await api.prayerCustomThemeRename(theme.id, name);
      await reload();
      await onChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const setColor = async (theme: PrayerCustomTheme, color: string | undefined) => {
    setError(null);
    try {
      await api.prayerCustomThemeSetColor(theme.id, color);
      await reload();
      await onChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const openDelete = async (theme: PrayerCustomTheme) => {
    setError(null);
    try {
      const usage = await api.prayerCustomThemeUsage(theme.id);
      setDeleteUsage(usage);
      setDeleteTarget(theme);
      setReassignTo("");
      setClearAssoc(usage === 0);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    setError(null);
    try {
      await api.prayerCustomThemeDelete(
        deleteTarget.id,
        reassignTo.trim() || undefined,
        clearAssoc,
      );
      setDeleteTarget(null);
      await reload();
      await onChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  if (!open) return null;

  return (
  <>
    <div className="vf-modal-backdrop prayer-modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="vf-modal-card prayer-form-dialog prayer-manage-themes"
        role="dialog"
        aria-modal
        aria-labelledby={titleId}
        onClick={(e) => e.stopPropagation()}
      >
        <header className="vf-modal-card__header prayer-form-dialog__header">
          <h2 id={titleId} className="vf-modal-card__title">
            Manage prayer themes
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
          {loading ? (
            <p className="vf-muted">Loading…</p>
          ) : (
            <ul className="prayer-manage-themes__list">
              {themes.map((t) => (
                <ThemeRow key={t.id} theme={t} onRename={rename} onSetColor={setColor} onDelete={() => void openDelete(t)} />
              ))}
              {themes.length === 0 ? (
                <li className="vf-muted">No custom themes saved yet.</li>
              ) : null}
            </ul>
          )}
          <fieldset className="prayer-form-fieldset">
            <legend className="vf-label">New custom theme</legend>
            <Input
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="Theme name"
              aria-label="New theme name"
            />
            <div className="prayer-color-pick prayer-manage-themes__colors">
              {PRAYER_CARD_COLORS.map((c) => (
                <button
                  key={c}
                  type="button"
                  className={`prayer-color-swatch${c === newColor ? " prayer-color-swatch--on" : ""}`}
                  style={{ background: c }}
                  aria-label={`Default color ${c}`}
                  onClick={() => setNewColor(c === newColor ? undefined : c)}
                />
              ))}
            </div>
            <Button size="sm" onClick={() => void createTheme()} disabled={!newName.trim()}>
              Create theme
            </Button>
          </fieldset>
        </div>
        <footer className="vf-modal-card__footer">
          <Button variant="primary" onClick={onClose}>
            Done
          </Button>
        </footer>
      </div>
    </div>

    {deleteTarget ? (
      <div className="vf-modal-backdrop prayer-modal-backdrop" role="presentation" onClick={() => setDeleteTarget(null)}>
        <div
          className="vf-modal-card prayer-form-dialog"
          role="alertdialog"
          aria-modal
          onClick={(e) => e.stopPropagation()}
        >
          <header className="vf-modal-card__header">
            <h2 className="vf-modal-card__title">Delete “{deleteTarget.name}”?</h2>
          </header>
          <div className="vf-modal-card__body">
            {deleteUsage > 0 ? (
              <>
                <p>
                  {deleteUsage} prayer card{deleteUsage === 1 ? "" : "s"} use this theme. Reassign them or clear the theme
                  field on those cards.
                </p>
                <label className="vf-label">
                  Reassign cards to
                  <Input
                    value={reassignTo}
                    onChange={(e) => {
                      setReassignTo(e.target.value);
                      setClearAssoc(false);
                    }}
                    placeholder="Theme name or built-in"
                  />
                </label>
                <label className="vf-label vf-inline-check">
                  <input
                    type="checkbox"
                    checked={clearAssoc}
                    onChange={(e) => {
                      setClearAssoc(e.target.checked);
                      if (e.target.checked) setReassignTo("");
                    }}
                  />
                  Clear theme on affected cards
                </label>
              </>
            ) : (
              <p>This removes the saved theme. Prayer cards are not deleted.</p>
            )}
          </div>
          <footer className="vf-modal-card__footer">
            <Button variant="ghost" onClick={() => setDeleteTarget(null)}>
              Cancel
            </Button>
            <Button variant="primary" onClick={() => void confirmDelete()}>
              Delete theme
            </Button>
          </footer>
        </div>
      </div>
    ) : null}
  </>
  );
}

function ThemeRow({
  theme,
  onRename,
  onSetColor,
  onDelete,
}: {
  theme: PrayerCustomTheme;
  onRename: (theme: PrayerCustomTheme, name: string) => void | Promise<void>;
  onSetColor: (theme: PrayerCustomTheme, color: string | undefined) => void | Promise<void>;
  onDelete: () => void;
}) {
  const [name, setName] = useState(theme.name);

  useEffect(() => {
    setName(theme.name);
  }, [theme.name]);

  return (
    <li className="prayer-manage-themes__row">
      <Input
        value={name}
        onChange={(e) => setName(e.target.value)}
        onBlur={() => {
          if (name.trim() && name !== theme.name && !isBuiltinPrayerTheme(name)) {
            void onRename(theme, name);
          } else {
            setName(theme.name);
          }
        }}
        aria-label={`Rename ${theme.name}`}
      />
      <div className="prayer-color-pick prayer-manage-themes__colors">
        {PRAYER_CARD_COLORS.map((c) => (
          <button
            key={c}
            type="button"
            className={`prayer-color-swatch${theme.default_color === c ? " prayer-color-swatch--on" : ""}`}
            style={{ background: c }}
            aria-label={`Set default color ${c}`}
            onClick={() => void onSetColor(theme, theme.default_color === c ? undefined : c)}
          />
        ))}
      </div>
      <Button variant="ghost" size="sm" onClick={onDelete}>
        Delete
      </Button>
    </li>
  );
}