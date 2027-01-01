import { useCallback, useEffect, useState } from "react";
import { api } from "../../api/client";
import type { PrayerCardSummary, VerseRef } from "../../types";
import { Button, Input, Textarea } from "../ui";

const CARD_COLORS = ["#6366f1", "#0ea5e9", "#22c55e", "#eab308", "#ec4899", "#8b5cf6"];

export function AddToPrayerCardDialog({
  open,
  scriptureRefs,
  onClose,
  onAttached,
}: {
  open: boolean;
  scriptureRefs: VerseRef[];
  onClose: () => void;
  onAttached?: (cardId: string) => void;
}) {
  const [cards, setCards] = useState<PrayerCardSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [mode, setMode] = useState<"pick" | "create">("pick");
  const [title, setTitle] = useState("");
  const [purpose, setPurpose] = useState("");
  const [theme, setTheme] = useState("");
  const [color, setColor] = useState(CARD_COLORS[0]);
  const [busy, setBusy] = useState(false);

  const reload = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const list = await api.prayerCardsList("all");
      setCards(list);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (open) {
      setMode("pick");
      setTitle("");
      setPurpose("");
      setTheme("");
      void reload();
    }
  }, [open, reload]);

  if (!open || scriptureRefs.length === 0) return null;

  const attach = async (cardId: string) => {
    setBusy(true);
    setError(null);
    try {
      await api.prayerCardAttachScripture(cardId, scriptureRefs);
      onAttached?.(cardId);
      onClose();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  const createAndAttach = async () => {
    if (!title.trim()) return;
    setBusy(true);
    setError(null);
    try {
      const card = await api.prayerCardCreate({
        title: title.trim(),
        purpose: purpose.trim(),
        theme: theme.trim(),
        color,
      });
      await api.prayerCardAttachScripture(card.id, scriptureRefs);
      onAttached?.(card.id);
      onClose();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  const refLabel = scriptureRefs
    .map((r) => `${r.osis_id} ${r.chapter}:${r.verse}`)
    .join(", ");

  return (
    <div className="vf-modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="vf-modal-card vf-modal-card--wide"
        role="dialog"
        aria-modal
        aria-labelledby="add-prayer-card-title"
        onClick={(e) => e.stopPropagation()}
      >
        <header className="vf-modal-card__header">
          <h2 id="add-prayer-card-title" className="vf-modal-card__title">
            Add to Prayer card
          </h2>
        </header>
        <section className="vf-modal-card__body">
          <p className="vf-hint">
            {scriptureRefs.length} passage reference{scriptureRefs.length === 1 ? "" : "s"}:{" "}
            <strong>{refLabel}</strong> ({scriptureRefs[0]?.edition_id})
          </p>
          {error && (
            <p className="library-annotations__message" role="alert">
              {error}
            </p>
          )}
          <div className="library-annotations__actions" style={{ marginBottom: 12 }}>
            <Button
              variant={mode === "pick" ? "primary" : "ghost"}
              size="sm"
              onClick={() => setMode("pick")}
            >
              Existing card
            </Button>
            <Button
              variant={mode === "create" ? "primary" : "ghost"}
              size="sm"
              onClick={() => setMode("create")}
            >
              New card
            </Button>
          </div>
          {mode === "pick" ? (
            <>
              {loading ? (
                <p>Loading cards…</p>
              ) : cards.length === 0 ? (
                <p>No prayer cards yet. Create a new card instead.</p>
              ) : (
                <ul className="prayer-pick-list">
                  {cards.map((c) => (
                    <li key={c.id}>
                      <button type="button" className="prayer-pick-list__row" onClick={() => void attach(c.id)} disabled={busy}>
                        <span className="prayer-pick-list__swatch" style={{ background: c.color }} aria-hidden />
                        <span>
                          <strong>{c.title}</strong>
                          {c.theme ? ` · ${c.theme}` : ""}
                        </span>
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </>
          ) : (
            <>
              <label className="vf-label">
                Title
                <Input value={title} onChange={(e) => setTitle(e.target.value)} autoFocus />
              </label>
              <label className="vf-label">
                Short purpose
                <Textarea value={purpose} onChange={(e) => setPurpose(e.target.value)} rows={2} />
              </label>
              <label className="vf-label">
                Theme
                <Input value={theme} onChange={(e) => setTheme(e.target.value)} />
              </label>
              <div className="prayer-color-pick">
                {CARD_COLORS.map((c) => (
                  <button
                    key={c}
                    type="button"
                    className={`prayer-color-swatch${c === color ? " prayer-color-swatch--on" : ""}`}
                    style={{ background: c }}
                    aria-label={`Color ${c}`}
                    onClick={() => setColor(c)}
                  />
                ))}
              </div>
            </>
          )}
        </section>
        <footer className="vf-modal-card__footer">
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
          {mode === "create" && (
            <Button variant="primary" onClick={() => void createAndAttach()} disabled={busy || !title.trim()}>
              Create and attach
            </Button>
          )}
        </footer>
      </div>
    </div>
  );
}