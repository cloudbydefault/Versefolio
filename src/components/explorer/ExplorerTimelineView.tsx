import { useEffect, useMemo, useState } from "react";
import { api } from "../../api/client";
import {
  CHRONOLOGY_JONES_LABEL,
  CHRONOLOGY_SCRIPTURE_LABEL,
  formatAstronomicalYear,
} from "../../lib/historicalDate";
import { formatTimelineDuration } from "../../lib/timelineDuration";
import { formatTimelineScriptureRefs } from "../../lib/timelineScriptureRef";
import type { ReferenceEventDetail, ReferenceHistoricalPeriod } from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import { Button, Input } from "../ui";

type ChronologyMode = "scripture" | "traditional";

export function ExplorerTimelineView({ tabs }: { tabs: ResearchTabsApi }) {
  const [periods, setPeriods] = useState<ReferenceHistoricalPeriod[]>([]);
  const [periodCounts, setPeriodCounts] = useState<Map<string, number>>(new Map());
  const [corpusTotal, setCorpusTotal] = useState(0);
  const [events, setEvents] = useState<ReferenceEventDetail[]>([]);
  const [mode, setMode] = useState<ChronologyMode>("scripture");
  const [query, setQuery] = useState("");
  const [periodFilter, setPeriodFilter] = useState<string>("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void api.referenceTimelinePeriods().then(setPeriods);
    void api.referenceTimelinePeriodCounts().then((rows) => {
      setPeriodCounts(new Map(rows.map((r) => [r.period_id, r.count])));
      setCorpusTotal(rows.reduce((n, r) => n + r.count, 0));
    });
  }, []);

  useEffect(() => {
    setBusy(true);
    const t = window.setTimeout(
      () => {
        void api
          .referenceTimelineEvents(
            600,
            mode === "scripture",
            periodFilter || undefined,
            query || undefined,
          )
          .then((rows) => {
            setEvents(rows);
            setBusy(false);
          })
          .catch(() => setBusy(false));
      },
      query.trim() ? 220 : 0,
    );
    return () => window.clearTimeout(t);
  }, [mode, periodFilter, query]);

  const modeNote =
    mode === "scripture" ? CHRONOLOGY_SCRIPTURE_LABEL : CHRONOLOGY_JONES_LABEL;

  const periodCountLabel = useMemo(() => {
    const countFor = (id: string) => periodCounts.get(id) ?? 0;
    return (id: string) => countFor(id);
  }, [periodCounts]);

  return (
    <div className="biblical-timeline">
      <header className="biblical-timeline__head">
        <h2>Biblical timeline</h2>
        <p className="vf-muted vf-small">{modeNote}</p>
        {mode === "scripture" && (
          <p className="vf-muted vf-small">
            Sequence follows narrative order with linked Scripture; book order is not always strict
            historical chronology.
          </p>
        )}
        {mode === "traditional" && (
          <p className="vf-muted vf-small">
            Dates use Floyd Nolen Jones / Theographic ISO astronomical years (traditional estimates,
            not independent history).
          </p>
        )}
      </header>
      <div className="biblical-timeline__toolbar">
        <div className="biblical-timeline__modes" role="tablist">
          <Button
            size="sm"
            variant={mode === "scripture" ? "primary" : "ghost"}
            onClick={() => setMode("scripture")}
            role="tab"
            aria-selected={mode === "scripture"}
          >
            Scripture order
          </Button>
          <Button
            size="sm"
            variant={mode === "traditional" ? "primary" : "ghost"}
            onClick={() => setMode("traditional")}
            role="tab"
            aria-selected={mode === "traditional"}
          >
            Traditional dates
          </Button>
        </div>
        <Input
          type="search"
          placeholder="Search events…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          aria-label="Search timeline events"
          className="biblical-timeline__search"
        />
      </div>
      {periods.length > 0 && (
        <div className="biblical-timeline__periods">
          <Button
            size="sm"
            variant={periodFilter === "" ? "primary" : "ghost"}
            onClick={() => setPeriodFilter("")}
          >
            All periods ({corpusTotal})
          </Button>
          {periods.map((p) => (
            <Button
              key={p.id}
              size="sm"
              variant={periodFilter === p.id ? "primary" : "ghost"}
              onClick={() => setPeriodFilter(p.id)}
            >
              {p.label} ({periodCountLabel(p.id)})
            </Button>
          ))}
        </div>
      )}
      <ul className="biblical-timeline__list" aria-busy={busy}>
        {events.map((ev) => (
          <li key={ev.id} className="biblical-timeline__item">
            <EventWhen mode={mode} ev={ev} />
            <div className="biblical-timeline__body">
              <Button size="sm" variant="ghost" onClick={() => void tabs.openEventTab(ev.id, ev.title)}>
                {ev.title}
              </Button>
              {ev.duration_label && (
                <span className="vf-muted vf-small">
                  Duration: {formatTimelineDuration(ev.duration_label)}
                </span>
              )}
              {mode === "scripture" && ev.scripture_refs && ev.scripture_refs.length > 0 && (
                <span className="vf-small biblical-timeline__refs">
                  {formatTimelineScriptureRefs(ev.scripture_refs)}
                </span>
              )}
              {ev.part_of_title && (
                <span className="vf-muted vf-small">Part of: {ev.part_of_title}</span>
              )}
              {ev.predecessor_title && (
                <span className="vf-muted vf-small">After: {ev.predecessor_title}</span>
              )}
            </div>
          </li>
        ))}
      </ul>
      {!busy && events.length === 0 && (
        <p className="vf-muted">No events match this filter.</p>
      )}
    </div>
  );
}

function EventWhen({ mode, ev }: { mode: ChronologyMode; ev: ReferenceEventDetail }) {
  if (mode === "scripture") {
    const refs = ev.scripture_refs ?? [];
    return (
      <span className="biblical-timeline__when biblical-timeline__when--scripture" title="Scripture reference">
        {formatTimelineScriptureRefs(refs)}
      </span>
    );
  }

  const precision = ev.date_precision ?? "";
  const unknown = precision === "unknown" || ev.start_year == null;
  const approximate =
    unknown || precision === "approximate_year" || precision === "unknown";
  const disputed = precision === "unknown";

  let core: string;
  if (ev.start_year != null) {
    core = formatAstronomicalYear(ev.start_year);
  } else if (ev.start_date_raw) {
    core = ev.start_date_raw;
  } else {
    core = "Unknown";
  }

  let label = core;
  if (approximate && core !== "Unknown") {
    label = `c. ${core}`;
  }
  if (disputed) {
    label = core === "Unknown" ? "Date unknown" : `${label} (disputed)`;
  }

  const title = [
    ev.chronology_model,
    "Traditional chronology estimate (Theographic / Jones).",
  ]
    .filter(Boolean)
    .join(" — ");

  return (
    <span className="biblical-timeline__when" title={title}>
      {label}
    </span>
  );
}