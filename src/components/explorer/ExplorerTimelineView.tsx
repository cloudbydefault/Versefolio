import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type { ReferenceEventDetail, ReferenceHistoricalPeriod } from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import { Button } from "../ui";

export function ExplorerTimelineView({ tabs }: { tabs: ResearchTabsApi }) {
  const [periods, setPeriods] = useState<ReferenceHistoricalPeriod[]>([]);
  const [events, setEvents] = useState<ReferenceEventDetail[]>([]);

  useEffect(() => {
    void (async () => {
      const [p, e] = await Promise.all([
        api.referenceTimelinePeriods(),
        api.referenceTimelineEvents(180),
      ]);
      setPeriods(p);
      setEvents(e);
    })();
  }, []);

  const minYear =
    events.reduce((m, e) => (e.start_year != null ? Math.min(m, e.start_year) : m), 0) || -2000;
  const maxYear =
    events.reduce((m, e) => (e.start_year != null ? Math.max(m, e.start_year) : m), 100) || 100;
  const span = Math.max(maxYear - minYear, 1);

  return (
    <div className="explorer-timeline">
      {periods.length > 0 && (
        <section className="explorer-timeline__periods">
          <h3>Historical periods</h3>
          <ul className="entity-chip-list">
            {periods.map((p) => (
              <li key={p.id}>
                <span className="entity-chip entity-chip--static">{p.label}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      <section>
        <h3>Events</h3>
        <ul className="explorer-timeline__events">
          {events.map((ev) => {
            const year = ev.start_year ?? minYear;
            const pct = ((year - minYear) / span) * 100;
            return (
              <li key={ev.id} className="explorer-timeline__event">
                <span className="explorer-timeline__year vf-mono">{ev.start_year ?? "—"}</span>
                <span
                  className="explorer-timeline__bar"
                  style={{ width: `${Math.max(8, pct)}%` }}
                  aria-hidden
                />
                <Button
                  size="sm"
                  variant="ghost"
                  onClick={() => void tabs.openEventTab(ev.id, ev.title)}
                >
                  {ev.title}
                </Button>
              </li>
            );
          })}
        </ul>
      </section>
    </div>
  );
}