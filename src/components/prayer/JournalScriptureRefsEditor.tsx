import { Pencil, Plus, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api } from "../../api/client";
import { groupJournalScriptureRefs } from "../../lib/prayerJournalUi";
import type { EditionInfo, VerseRef } from "../../types";
import { Button, Input, Select } from "../ui";

type PassageGroup = ReturnType<typeof groupJournalScriptureRefs>[number];

export function JournalScriptureRefsEditor({
  refs,
  onChange,
  defaultEditionId,
}: {
  refs: VerseRef[];
  onChange: (next: VerseRef[]) => void;
  defaultEditionId: string;
}) {
  const [editions, setEditions] = useState<EditionInfo[]>([]);
  const [editionId, setEditionId] = useState(defaultEditionId);
  const [addQuery, setAddQuery] = useState("");
  const [addError, setAddError] = useState<string | null>(null);
  const [addBusy, setAddBusy] = useState(false);
  const [labels, setLabels] = useState<Record<string, string>>({});
  const [editingKey, setEditingKey] = useState<string | null>(null);
  const [editQuery, setEditQuery] = useState("");
  const [editEdition, setEditEdition] = useState(defaultEditionId);
  const [editError, setEditError] = useState<string | null>(null);

  useEffect(() => {
    void api.editions().then(setEditions).catch(() => setEditions([]));
  }, []);

  useEffect(() => {
    setEditionId(defaultEditionId);
    setEditEdition(defaultEditionId);
  }, [defaultEditionId]);

  const groups = groupJournalScriptureRefs(refs);

  useEffect(() => {
    let cancelled = false;
    const load = async () => {
      const next: Record<string, string> = {};
      for (const g of groups) {
        try {
          next[g.key] = await api.scriptureLabelVerseRefs(g.refs);
        } catch {
          next[g.key] = `${g.osis_id} ${g.chapter} (${g.edition_id})`;
        }
      }
      if (!cancelled) setLabels(next);
    };
    void load();
    return () => {
      cancelled = true;
    };
  }, [groups]);

  const mergeRefs = useCallback(
    (incoming: VerseRef[], replaceKey?: string) => {
      const without =
        replaceKey == null
          ? refs
          : refs.filter(
              (r) => `${r.edition_id}\0${r.osis_id}\0${r.chapter}` !== replaceKey,
            );
      const keys = new Set(without.map((r) => `${r.edition_id}:${r.osis_id}:${r.chapter}:${r.verse}`));
      const merged = [...without];
      for (const r of incoming) {
        const k = `${r.edition_id}:${r.osis_id}:${r.chapter}:${r.verse}`;
        if (!keys.has(k)) {
          keys.add(k);
          merged.push(r);
        }
      }
      merged.sort((a, b) => {
        const byEd = a.edition_id.localeCompare(b.edition_id);
        if (byEd) return byEd;
        const byOsis = a.osis_id.localeCompare(b.osis_id);
        if (byOsis) return byOsis;
        if (a.chapter !== b.chapter) return a.chapter - b.chapter;
        return a.verse - b.verse;
      });
      onChange(merged);
    },
    [onChange, refs],
  );

  const onAdd = async () => {
    if (!addQuery.trim()) return;
    setAddBusy(true);
    setAddError(null);
    try {
      const { refs: parsed } = await api.scriptureParseCitations(addQuery.trim(), editionId);
      mergeRefs(parsed);
      setAddQuery("");
    } catch (e) {
      setAddError(e instanceof Error ? e.message : String(e));
    } finally {
      setAddBusy(false);
    }
  };

  const startEdit = (g: PassageGroup) => {
    setEditingKey(g.key);
    setEditQuery(labels[g.key] ?? "");
    setEditEdition(g.edition_id);
    setEditError(null);
  };

  const saveEdit = async () => {
    if (!editingKey) return;
    setEditError(null);
    try {
      const { refs: parsed } = await api.scriptureParseCitations(editQuery.trim(), editEdition);
      mergeRefs(parsed, editingKey);
      setEditingKey(null);
    } catch (e) {
      setEditError(e instanceof Error ? e.message : String(e));
    }
  };

  const removeGroup = (g: PassageGroup) => {
    onChange(
      refs.filter(
        (r) =>
          !(
            r.edition_id === g.edition_id &&
            r.osis_id === g.osis_id &&
            r.chapter === g.chapter
          ),
      ),
    );
    if (editingKey === g.key) setEditingKey(null);
  };

  return (
    <fieldset className="prayer-form-fieldset prayer-refs-fieldset">
      <legend className="vf-label">Scripture references</legend>
      {groups.length > 0 ? (
        <ul className="prayer-journal-ref-list">
          {groups.map((g) => (
            <li key={g.key}>
              {editingKey === g.key ? (
                <div className="prayer-journal-ref-edit">
                  <Select value={editEdition} onChange={(e) => setEditEdition(e.target.value)}>
                    {editions.map((ed) => (
                      <option key={ed.id} value={ed.id}>
                        {ed.label}
                      </option>
                    ))}
                  </Select>
                  <Input
                    value={editQuery}
                    onChange={(e) => setEditQuery(e.target.value)}
                    aria-label="Edit reference"
                  />
                  {editError ? (
                    <p className="prayer-workspace__error" role="alert">
                      {editError}
                    </p>
                  ) : null}
                  <div className="prayer-journal-ref-edit__actions">
                    <Button variant="ghost" size="sm" onClick={() => setEditingKey(null)}>
                      Cancel
                    </Button>
                    <Button variant="primary" size="sm" onClick={() => void saveEdit()}>
                      Apply
                    </Button>
                  </div>
                </div>
              ) : (
                <>
                  <span className="prayer-journal-ref-list__label">
                    {labels[g.key] ?? "…"}
                    <span className="vf-muted"> · {g.edition_id}</span>
                  </span>
                  <div className="prayer-journal-ref-list__actions">
                    <Button variant="ghost" size="sm" title="Edit reference" onClick={() => startEdit(g)}>
                      <Pencil size={14} />
                    </Button>
                    <Button variant="ghost" size="sm" title="Remove reference" onClick={() => removeGroup(g)}>
                      <Trash2 size={14} />
                    </Button>
                  </div>
                </>
              )}
            </li>
          ))}
        </ul>
      ) : (
        <p className="vf-muted prayer-journal-ref-empty">No scripture references yet.</p>
      )}
      <div className="prayer-journal-ref-add">
        <Select value={editionId} onChange={(e) => setEditionId(e.target.value)} aria-label="Edition">
          {editions.map((ed) => (
            <option key={ed.id} value={ed.id}>
              {ed.label}
            </option>
          ))}
        </Select>
        <Input
          value={addQuery}
          onChange={(e) => setAddQuery(e.target.value)}
          placeholder="e.g. John 3:16; Romans 8:28–30"
          aria-label="Scripture reference"
        />
        <Button size="sm" disabled={addBusy || !addQuery.trim()} onClick={() => void onAdd()}>
          <Plus size={14} />
          Add
        </Button>
      </div>
      {addError ? (
        <p className="prayer-workspace__error" role="alert">
          {addError}
        </p>
      ) : null}
    </fieldset>
  );
}