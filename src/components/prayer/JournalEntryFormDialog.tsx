import { X } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { api } from "../../api/client";
import type { PrayerJournalEntry, VerseRef } from "../../types";
import { Button, Input, Select, Textarea } from "../ui";
import { JournalScriptureRefsEditor } from "./JournalScriptureRefsEditor";

const ENTRY_KINDS: { id: string; label: string }[] = [
  { id: "request", label: "Prayer request" },
  { id: "note", label: "Personal note" },
  { id: "event", label: "Event / update" },
  { id: "scripture", label: "Scripture" },
  { id: "thanksgiving", label: "Thanksgiving" },
  { id: "answered", label: "Answered prayer" },
];

export function JournalEntryFormDialog({
  open,
  mode,
  cardId,
  entry,
  defaultEditionId,
  onClose,
  onSaved,
}: {
  open: boolean;
  mode: "create" | "edit";
  cardId: string;
  entry: PrayerJournalEntry | null;
  defaultEditionId: string;
  onClose: () => void;
  onSaved: () => void | Promise<void>;
}) {
  const titleId = useId();
  const [kind, setKind] = useState("request");
  const [body, setBody] = useState("");
  const [entryDate, setEntryDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [country, setCountry] = useState("");
  const [city, setCity] = useState("");
  const [scriptureRefs, setScriptureRefs] = useState<VerseRef[]>([]);
  const [busy, setBusy] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
  if (mode === "edit" && entry) {
      setKind(entry.entry_kind);
      setBody(entry.body);
      setEntryDate(entry.entry_date);
      setCountry(entry.country ?? "");
      setCity(entry.city ?? "");
      setScriptureRefs([...entry.scripture_refs]);
    } else {
      setKind("request");
      setBody("");
      setEntryDate(new Date().toISOString().slice(0, 10));
      setCountry("");
      setCity("");
      setScriptureRefs([]);
    }
    setSaveError(null);
    setBusy(false);
  }, [entry, mode, open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose, open]);

  if (!open) return null;
  if (mode === "edit" && !entry) return null;

  const save = async () => {
    if (!body.trim()) return;
    setBusy(true);
    setSaveError(null);
    try {
      if (mode === "edit" && entry) {
        await api.prayerJournalUpdate({
          entryId: entry.id,
          entryKind: kind,
          body: body.trim(),
          entryDate,
          country: country.trim() || undefined,
          city: city.trim() || undefined,
          scriptureRefs,
        });
      } else {
        await api.prayerJournalCreate({
          cardId,
          entryKind: kind,
          body: body.trim(),
          entryDate,
          country: country.trim() || undefined,
          city: city.trim() || undefined,
          scriptureRefs,
        });
      }
      await onSaved();
      onClose();
    } catch (e) {
      setSaveError(e instanceof Error ? e.message : String(e));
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
            {mode === "edit" ? "Edit journal entry" : "New journal entry"}
          </h2>
          <Button variant="ghost" size="icon" aria-label="Close" onClick={onClose}>
            <X size={18} />
          </Button>
        </header>
        <div className="vf-modal-card__body">
          {saveError ? (
            <p className="prayer-workspace__error" role="alert">
              {saveError}
            </p>
          ) : null}
          <label className="vf-label">
            Type
            <Select value={kind} onChange={(e) => setKind(e.target.value)}>
              {ENTRY_KINDS.map((k) => (
                <option key={k.id} value={k.id}>
                  {k.label}
                </option>
              ))}
            </Select>
          </label>
          <label className="vf-label">
            Date
            <Input type="date" value={entryDate} onChange={(e) => setEntryDate(e.target.value)} />
          </label>
          <label className="vf-label">
            Entry
            <Textarea value={body} onChange={(e) => setBody(e.target.value)} rows={4} />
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
              <Input value={city} onChange={(e) => setCity(e.target.value)} placeholder="City" aria-label="City" />
            </div>
          </fieldset>
          <JournalScriptureRefsEditor
            refs={scriptureRefs}
            onChange={setScriptureRefs}
            defaultEditionId={defaultEditionId}
          />
        </div>
        <footer className="vf-modal-card__footer">
          <Button variant="ghost" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
          <Button variant="primary" onClick={() => void save()} disabled={busy || !body.trim()}>
            Save
          </Button>
        </footer>
      </div>
    </div>
  );
}