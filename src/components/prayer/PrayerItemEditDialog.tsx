import { X } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { api } from "../../api/client";
import { prayerRequestDate } from "../../lib/prayerJournalUi";
import type { PrayerItem } from "../../types";
import { Button, Input, Textarea } from "../ui";

export function PrayerItemEditDialog({
  open,
  item,
  onClose,
  onSaved,
}: {
  open: boolean;
  item: PrayerItem | null;
  onClose: () => void;
  onSaved: () => void | Promise<void>;
}) {
  const titleId = useId();
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [requestDate, setRequestDate] = useState("");
  const [country, setCountry] = useState("");
  const [city, setCity] = useState("");
  const [answered, setAnswered] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!open || !item) return;
    setTitle(item.title);
    setBody(item.body);
    setRequestDate(prayerRequestDate(item));
    setCountry(item.country ?? "");
    setCity(item.city ?? "");
    setAnswered(item.is_answered);
  }, [item, open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose, open]);

  if (!open || !item) return null;

  const save = async () => {
    setBusy(true);
    try {
      await api.prayerItemUpdate({
        itemId: item.id,
        title: title.trim() || "Prayer",
        body,
        country: country.trim() || undefined,
        city: city.trim() || undefined,
        requestDate,
        isAnswered: answered,
      });
      await onSaved();
      onClose();
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="vf-modal-backdrop prayer-modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="vf-modal-card vf-modal-card--wide prayer-form-dialog"
        role="dialog"
        aria-modal
        aria-labelledby={titleId}
        onClick={(e) => e.stopPropagation()}
      >
        <header className="vf-modal-card__header prayer-form-dialog__header">
          <h2 id={titleId} className="vf-modal-card__title">
            Edit prayer
          </h2>
          <Button variant="ghost" size="icon" aria-label="Close" onClick={onClose}>
            <X size={18} />
          </Button>
        </header>
        <div className="vf-modal-card__body">
          <label className="vf-label">
            Title
            <Input value={title} onChange={(e) => setTitle(e.target.value)} autoFocus />
          </label>
          <label className="vf-label">
            Request
            <Textarea value={body} onChange={(e) => setBody(e.target.value)} rows={3} />
          </label>
          <label className="vf-label">
            Date
            <Input type="date" value={requestDate} onChange={(e) => setRequestDate(e.target.value)} />
          </label>
          <fieldset className="prayer-form-fieldset">
            <legend className="vf-label">Location (optional)</legend>
            <div className="prayer-card-dialog__row">
              <Input
                value={country}
                onChange={(e) => setCountry(e.target.value)}
                placeholder="Country"
                aria-label="Country"
              />
              <Input
                value={city}
                onChange={(e) => setCity(e.target.value)}
                placeholder="City"
                aria-label="City"
              />
            </div>
          </fieldset>
          <label className="prayer-checkbox-row">
            <input type="checkbox" checked={answered} onChange={(e) => setAnswered(e.target.checked)} />
            Mark as answered
          </label>
        </div>
        <footer className="vf-modal-card__footer">
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
          <Button variant="primary" onClick={() => void save()} disabled={busy}>
            Save
          </Button>
        </footer>
      </div>
    </div>
  );
}