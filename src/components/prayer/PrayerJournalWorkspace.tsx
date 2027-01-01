import { ArrowLeft, Check, Pencil, Plus, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api } from "../../api/client";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import { groupJournalScriptureRefs, prayerRequestDate, sortJournalEntriesDesc } from "../../lib/prayerJournalUi";
import { primaryRefForPassageGroup } from "../../lib/scriptureNavigation";
import type {
  PrayerCardDetail,
  PrayerCardFilter,
  PrayerCardSummary,
  PrayerJournalEntry,
  PrayerItem,
  VerseRef,
} from "../../types";
import { Button, Input, Select, Textarea } from "../ui";
import { JournalEntryFormDialog } from "./JournalEntryFormDialog";
import { PrayerCardFormDialog } from "./PrayerCardFormDialog";
import { PrayerItemEditDialog } from "./PrayerItemEditDialog";

function formatShortDate(iso: string) {
  try {
    return new Date(iso).toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" });
  } catch {
    return iso;
  }
}

function locationLabel(country?: string | null, city?: string | null) {
  const parts = [city, country].filter(Boolean);
  return parts.length ? parts.join(", ") : "";
}

export function PrayerJournalWorkspace({ tabs }: { tabs: ResearchTabsApi }) {
  const [filter, setFilter] = useState<PrayerCardFilter>("ongoing");
  const [search, setSearch] = useState("");
  const [cards, setCards] = useState<PrayerCardSummary[]>([]);
  const [loading, setLoading] = useState(true);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [detail, setDetail] = useState<PrayerCardDetail | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [editorOpen, setEditorOpen] = useState(false);
  const [editCard, setEditCard] = useState<PrayerCardSummary | null>(null);
  const [defaultEditionId, setDefaultEditionId] = useState("BSB");

  useEffect(() => {
    void api.init().then((s) => setDefaultEditionId(s.default_edition_id)).catch(() => {});
  }, []);

  const refreshList = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const list = await api.prayerCardsList(filter, search.trim() || undefined);
      setCards(list);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  }, [filter, search]);

  const loadDetail = useCallback(async (cardId: string) => {
    setError(null);
    try {
      const d = await api.prayerCardGet(cardId);
      setDetail(d);
      setSelectedId(cardId);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  }, []);

  useEffect(() => {
    void refreshList();
  }, [refreshList]);

  useEffect(() => {
    if (!selectedId) {
      setDetail(null);
      return;
    }
    void loadDetail(selectedId);
  }, [loadDetail, selectedId]);

  const openCreate = () => {
    setEditCard(null);
    setEditorOpen(true);
  };

  const openEdit = (card: PrayerCardSummary) => {
    setEditCard(card);
    setEditorOpen(true);
  };

  const closeEditor = () => {
    setEditorOpen(false);
    setEditCard(null);
  };

  const onNavigateScripture = (ref: VerseRef) => {
    void tabs.openScriptureRef(ref);
  };

  const onBackFromDetail = () => {
    closeEditor();
    setSelectedId(null);
    void refreshList();
  };

  const showDetail = Boolean(selectedId && detail);

  return (
    <div className="prayer-workspace" data-vf-ui-marker="prayer-journal-v4">
      {showDetail && detail ? (
        <PrayerCardDetailView
          detail={detail}
          error={error}
          onBack={onBackFromDetail}
          onEdit={() => openEdit(detail.summary)}
          onRefresh={() => loadDetail(selectedId!)}
          onNavigateScripture={onNavigateScripture}
          defaultEditionId={defaultEditionId}
        />
      ) : (
        <>
          <header className="prayer-workspace__toolbar">
            <Input
              type="search"
              placeholder="Search title, prayers, theme, location…"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              className="prayer-workspace__search"
              aria-label="Search prayer cards"
            />
            <Select
              aria-label="Filter prayer cards"
              value={filter}
              onChange={(e) => setFilter(e.target.value as PrayerCardFilter)}
            >
              <option value="ongoing">Ongoing</option>
              <option value="answered">Answered prayers</option>
              <option value="archived">Archived</option>
              <option value="all">All</option>
            </Select>
            <Button onClick={openCreate}>
              <Plus size={16} />
              New card
            </Button>
          </header>

          {error && (
            <p className="prayer-workspace__error" role="alert">
              {error}
            </p>
          )}

          {loading ? (
            <p className="prayer-workspace__muted">Loading…</p>
          ) : cards.length === 0 ? (
            <p className="prayer-workspace__muted">
              No prayer cards yet. Create one to track requests, notes, and answers.
            </p>
          ) : (
            <div className="prayer-card-grid">
              {cards.map((card) => (
                <button
                  key={card.id}
                  type="button"
                  className="prayer-card"
                  style={{ borderTopColor: card.color }}
                  onClick={() => void loadDetail(card.id)}
                >
                  <h3 className="prayer-card__title">{card.title}</h3>
                  {card.theme ? <span className="prayer-card__theme">{card.theme}</span> : null}
                  {card.purpose ? <p className="prayer-card__purpose">{card.purpose}</p> : null}
                  {locationLabel(card.country, card.city) ? (
                    <p className="prayer-card__loc">{locationLabel(card.country, card.city)}</p>
                  ) : null}
                  <dl className="prayer-card__meta">
                    <div>
                      <dt>Prayers</dt>
                      <dd>{card.prayer_count}</dd>
                    </div>
                    <div>
                      <dt>Journal</dt>
                      <dd>{card.journal_entry_count}</dd>
                    </div>
                    <div>
                      <dt>Answered</dt>
                      <dd>{card.answered_prayer_count}</dd>
                    </div>
                  </dl>
                  <footer className="prayer-card__footer">
                    <span>Updated {formatShortDate(card.updated_at)}</span>
                    {card.status === "archived" ? <span className="prayer-card__badge">Archived</span> : null}
                  </footer>
                </button>
              ))}
            </div>
          )}
        </>
      )}

      <PrayerCardFormDialog
        open={editorOpen}
        card={editCard}
        onClose={closeEditor}
        onSaved={async (saved) => {
          closeEditor();
          await refreshList();
          if (selectedId === saved.id) {
            await loadDetail(saved.id);
          }
        }}
      />
    </div>
  );
}

function PrayerCardDetailView({
  detail,
  error,
  onBack,
  onEdit,
  onRefresh,
  onNavigateScripture,
  defaultEditionId,
}: {
  detail: PrayerCardDetail;
  error: string | null;
  onBack: () => void;
  onEdit: () => void;
  onRefresh: () => void;
  onNavigateScripture: (ref: VerseRef) => void;
  defaultEditionId: string;
}) {
  const { summary, prayers, journal } = detail;
  const [confirmDelete, setConfirmDelete] = useState(false);

  const toggleArchive = async () => {
    await api.prayerCardSetArchived(summary.id, summary.status !== "archived");
    onRefresh();
  };

  const deleteCard = async () => {
    await api.prayerCardDelete(summary.id);
    onBack();
  };

  return (
    <div className="prayer-detail">
      <header className="prayer-detail__header">
        <Button variant="ghost" size="sm" onClick={onBack}>
          <ArrowLeft size={16} />
          All cards
        </Button>
        <div className="prayer-detail__actions">
          <Button variant="ghost" size="sm" onClick={onEdit}>
            Edit card
          </Button>
          <Button variant="ghost" size="sm" onClick={() => void toggleArchive()}>
            {summary.status === "archived" ? "Restore" : "Archive"}
          </Button>
          <Button variant="ghost" size="sm" onClick={() => setConfirmDelete(true)}>
            <Trash2 size={14} />
            Delete
          </Button>
        </div>
      </header>

      <div className="prayer-detail__hero" style={{ borderLeftColor: summary.color }}>
        <h2>{summary.title}</h2>
        {summary.purpose ? <p>{summary.purpose}</p> : null}
        <p className="prayer-detail__meta">
          {[summary.theme, locationLabel(summary.country, summary.city)].filter(Boolean).join(" · ")}
        </p>
      </div>

      {error ? (
        <p className="prayer-workspace__error" role="alert">
          {error}
        </p>
      ) : null}

      <section className="prayer-detail__section">
        <PrayerItemsPanel cardId={summary.id} items={prayers} onRefresh={onRefresh} />
      </section>

      <section className="prayer-detail__section">
        <JournalPanel
          cardId={summary.id}
          entries={journal}
          onRefresh={onRefresh}
          onNavigateScripture={onNavigateScripture}
          defaultEditionId={defaultEditionId}
        />
      </section>

      {confirmDelete && (
        <ConfirmDialog
          title="Delete prayer card?"
          body="This permanently removes the card, all prayers, and journal entries."
          confirmLabel="Delete"
          onCancel={() => setConfirmDelete(false)}
          onConfirm={() => void deleteCard()}
        />
      )}
    </div>
  );
}

function PrayerItemsPanel({
  cardId,
  items,
  onRefresh,
}: {
  cardId: string;
  items: PrayerItem[];
  onRefresh: () => void;
}) {
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [editItem, setEditItem] = useState<PrayerItem | null>(null);

  const addPrayer = async () => {
    if (!title.trim() && !body.trim()) return;
    await api.prayerItemCreate({ cardId, title: title.trim() || "Prayer", body });
    setTitle("");
    setBody("");
    onRefresh();
  };

  return (
    <>
      <h3>Prayers</h3>
      <ul className="prayer-items">
        {items.map((p) => (
          <li key={p.id} className={p.is_answered ? "prayer-items__row prayer-items__row--answered" : "prayer-items__row"}>
            <div>
              <strong>{p.title}</strong>
              {p.body ? <p>{p.body}</p> : null}
              <span className="prayer-items__date">{formatShortDate(prayerRequestDate(p))}</span>
              {locationLabel(p.country, p.city) ? (
                <span className="prayer-workspace__muted"> · {locationLabel(p.country, p.city)}</span>
              ) : null}
            </div>
            <PrayerItemControls
              onEdit={() => setEditItem(p)}
              onToggleAnswered={() =>
                void api.prayerItemSetAnswered(p.id, !p.is_answered).then(onRefresh)
              }
              onDelete={() => void api.prayerItemDelete(p.id).then(onRefresh)}
              answered={p.is_answered}
            />
          </li>
        ))}
      </ul>
      <p className="prayer-detail__new">
        <Input placeholder="Title" value={title} onChange={(e) => setTitle(e.target.value)} />
        <Textarea placeholder="Prayer request" value={body} onChange={(e) => setBody(e.target.value)} rows={2} />
        <Button size="sm" onClick={() => void addPrayer()}>
          <Plus size={14} />
          Add prayer
        </Button>
      </p>

      <PrayerItemEditDialog
        open={editItem !== null}
        item={editItem}
        onClose={() => setEditItem(null)}
        onSaved={onRefresh}
      />
    </>
  );
}

function PrayerItemControls({
  answered,
  onEdit,
  onToggleAnswered,
  onDelete,
}: {
  answered: boolean;
  onEdit: () => void;
  onToggleAnswered: () => void;
  onDelete: () => void;
}) {
  return (
    <div className="prayer-items__controls">
      <Button variant="ghost" size="sm" title="Edit prayer" onClick={onEdit}>
        <Pencil size={14} />
      </Button>
      <Button variant="ghost" size="sm" title={answered ? "Mark ongoing" : "Mark answered"} onClick={onToggleAnswered}>
        <Check size={14} className={answered ? "prayer-items__check--on" : undefined} />
      </Button>
      <Button variant="ghost" size="sm" title="Delete prayer" onClick={onDelete}>
        <Trash2 size={14} />
      </Button>
    </div>
  );
}

function JournalEntryScriptureLinks({
  entry,
  onNavigateScripture,
}: {
  entry: PrayerJournalEntry;
  onNavigateScripture: (ref: VerseRef) => void;
}) {
  const [labels, setLabels] = useState<Record<string, string>>({});

  useEffect(() => {
    let cancelled = false;
    const groups = groupJournalScriptureRefs(entry.scripture_refs);
    const load = async () => {
      const next: Record<string, string> = {};
      for (const g of groups) {
        try {
          next[g.key] = await api.scriptureLabelVerseRefs(g.refs);
        } catch {
          next[g.key] = `${g.osis_id} ${g.chapter}`;
        }
      }
      if (!cancelled) setLabels(next);
    };
    void load();
    return () => {
      cancelled = true;
    };
  }, [entry.scripture_refs]);

  const groups = groupJournalScriptureRefs(entry.scripture_refs);

  return (
    <ul className="prayer-journal__refs">
      {groups.map((g) => (
        <li key={g.key}>
          <button
            type="button"
            className="vf-research-link"
            onClick={() => {
              const anchor = primaryRefForPassageGroup(g.refs);
              if (anchor) onNavigateScripture(anchor);
            }}
          >
            {labels[g.key] ?? "…"}
          </button>
          <span className="vf-muted"> · {g.edition_id}</span>
        </li>
      ))}
    </ul>
  );
}

function JournalPanel({
  cardId,
  entries,
  onRefresh,
  onNavigateScripture,
  defaultEditionId,
}: {
  cardId: string;
  entries: PrayerJournalEntry[];
  onRefresh: () => void;
  onNavigateScripture: (ref: VerseRef) => void;
  defaultEditionId: string;
}) {
  const [formMode, setFormMode] = useState<"create" | "edit" | null>(null);
  const [editEntry, setEditEntry] = useState<PrayerJournalEntry | null>(null);
  const [deleteEntry, setDeleteEntry] = useState<PrayerJournalEntry | null>(null);

  const sorted = sortJournalEntriesDesc(entries);

  return (
    <>
      <div className="prayer-journal__header-row">
        <h3>Journal</h3>
        <Button size="sm" onClick={() => setFormMode("create")}>
          <Plus size={14} />
          New entry
        </Button>
      </div>
      <ol className="prayer-journal">
        {sorted.map((e) => (
          <li key={e.id}>
            <header>
              <span className="prayer-journal__kind">{e.entry_kind}</span>
              <time dateTime={e.entry_date}>{e.entry_date}</time>
              {locationLabel(e.country, e.city) ? <span>{locationLabel(e.country, e.city)}</span> : null}
            </header>
            <p>{e.body}</p>
            {e.scripture_refs.length > 0 ? (
              <JournalEntryScriptureLinks entry={e} onNavigateScripture={onNavigateScripture} />
            ) : null}
            <div className="prayer-journal__actions">
              <Button
                variant="ghost"
                size="sm"
                onClick={() => {
                  setEditEntry(e);
                  setFormMode("edit");
                }}
              >
                <Pencil size={14} />
                Edit
              </Button>
              <Button variant="ghost" size="sm" onClick={() => setDeleteEntry(e)}>
                <Trash2 size={14} />
                Delete
              </Button>
            </div>
          </li>
        ))}
      </ol>

      <JournalEntryFormDialog
        open={formMode !== null}
        mode={formMode === "create" ? "create" : "edit"}
        cardId={cardId}
        entry={formMode === "edit" ? editEntry : null}
        defaultEditionId={defaultEditionId}
        onClose={() => {
          setFormMode(null);
          setEditEntry(null);
        }}
        onSaved={onRefresh}
      />

      {deleteEntry && (
        <ConfirmDialog
          title="Delete journal entry?"
          body={
            deleteEntry.entry_kind === "answered"
              ? "This removes the answered-prayer journal entry. The prayer item itself is not changed."
              : "This permanently removes the journal entry and its scripture links."
          }
          confirmLabel="Delete"
          onCancel={() => setDeleteEntry(null)}
          onConfirm={() => {
            void api.prayerJournalDelete(deleteEntry.id).then(() => {
              setDeleteEntry(null);
              onRefresh();
            });
          }}
        />
      )}
    </>
  );
}

function ConfirmDialog({
  title,
  body,
  confirmLabel,
  onCancel,
  onConfirm,
}: {
  title: string;
  body: string;
  confirmLabel: string;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onCancel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onCancel]);

  return (
    <div className="vf-modal-backdrop prayer-modal-backdrop" role="presentation" onClick={onCancel}>
      <div className="vf-modal-card prayer-form-dialog" role="alertdialog" aria-modal onClick={(e) => e.stopPropagation()}>
        <header className="vf-modal-card__header prayer-form-dialog__header">
          <h2 className="vf-modal-card__title">{title}</h2>
        </header>
        <div className="vf-modal-card__body">
          <p>{body}</p>
        </div>
        <footer className="vf-modal-card__footer">
          <Button variant="ghost" onClick={onCancel}>
            Cancel
          </Button>
          <Button variant="primary" onClick={onConfirm}>
            {confirmLabel}
          </Button>
        </footer>
      </div>
    </div>
  );
}