import { useEffect, useMemo, useState } from "react";
import { api } from "../../api/client";
import {
  CHRONOLOGY_JONES_LABEL,
  CHRONOLOGY_SCRIPTURE_LABEL,
  formatAstronomicalYear,
} from "../../lib/historicalDate";
import type { ReferenceEventDetail, ReferenceHistoricalPeriod } from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import { Button, Input } from "../ui";

type ChronologyMode = "scripture" | "traditional";

export function ExplorerTimelineView({ tabs }: { tabs: ResearchTabsApi }) {
  const [periods, setPeriods] = useState<ReferenceHistoricalPeriod[]>([]);
  const [events, setEvents] = useState<ReferenceEventDetail[]>([]);
  const [mode, setMode] = useState<ChronologyMode>("scripture");
  const [query, setQuery] = useState("");
  const [periodFilter, setPeriodFilter] = useState<string>("");

  useEffect(() => {
    void api.referenceTimelinePeriods().then(setPeriods);
  }, []);

  useEffect(() => {
    void api.referenceTimelineEvents(450, mode === "scripture").then(setEvents);
  }, [mode]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return events.filter((ev) => {
      if (periodFilter && ev.period_id !== periodFilter) return false;
      if (!q) return true;
      return (
        ev.title.toLowerCase().includes(q) ||
        (ev.predecessor_title?.toLowerCase().includes(q) ?? false) ||
        (ev.part_of_title?.toLowerCase().includes(q) ?? false)
      );
    });
  }, [events, periodFilter, query]);

  const modeNote =
    mode === "scripture" ? CHRONOLOGY_SCRIPTURE_LABEL : CHRONOLOGY_JONES_LABEL;

  return (
    <div className="biblical-timeline">
      <header className="biblical-timeline__head">
        <h2>Biblical timeline</h2>
        <p className="vf-muted vf-small">{modeNote}</p>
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
            All periods
          </Button>
          {periods.map((p) => (
            <Button
              key={p.id}
              size="sm"
              variant={periodFilter === p.id ? "primary" : "ghost"}
              onClick={() => setPeriodFilter(p.id)}
            >
              {p.label}
            </Button>
          ))}
        </div>
      )}
      <ul className="biblical-timeline__list">
        {filtered.map((ev) => (
          <li key={ev.id} className="biblical-timeline__item">
            <EventWhen mode={mode} ev={ev} />
            <div className="biblical-timeline__body">
              <Button size="sm" variant="ghost" onClick={() => void tabs.openEventTab(ev.id, ev.title)}>
                {ev.title}
              </Button>
              {ev.duration_label && (
                <span className="vf-muted vf-small">Duration: {ev.duration_label}</span>
              )}
              {ev.part_of_title && (
                <span className="vf-muted vf-small">Part of: {ev.part_of_title}</span>
              )}
              {ev.predecessor_title && (
                <span className="vf-muted vf-small">After: {ev.predecessor_title}</span>
              )}
              {ev.date_precision === "calendar_day" && ev.start_date_raw && (
                <span className="vf-small vf-mono">{ev.start_date_raw}</span>
              )}
            </div>
          </li>
        ))}
      </ul>
      {filtered.length === 0 && (
        <p className="vf-muted">No events match this filter.</p>
      )}
    </div>
  );
}

function EventWhen({ mode, ev }: { mode: ChronologyMode; ev: ReferenceEventDetail }) {
  if (mode === "traditional") {
    const approx =
      ev.date_precision === "approximate_year" || ev.date_precision === "unknown";
    const core =
      ev.start_year != null
        ? formatAstronomicalYear(ev.start_year)
        : ev.start_date_raw ?? "Unknown";
    const label = approx && core !== "Unknown" ? `c. ${core}` : core;
    return (
      <span className="biblical-timeline__when" title={ev.chronology_model ?? undefined}>
        {label}
      </span>
    );
  }
  if (ev.sort_key != null) {
    return <span className="biblical-timeline__when vf-mono">{ev.sort_key.toFixed(2)}</span>;
  }
  return <span className="biblical-timeline__when vf-muted">—</span>;
}