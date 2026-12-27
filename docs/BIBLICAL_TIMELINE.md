# Biblical timeline

Events and people dates come from bundled **Theographic** data (Jones traditional chronology for events/people). Verse-level **TSK/Ussher `yearNum`** is a separate model — see `docs/CHRONOLOGY_AUDIT.md`.

Reference fingerprint (timeline periods): `0.4.0-beta.1-timeline-periods-1`

## UI modes (Explorer → Timeline)

| Mode | Ordering | Dates shown |
|------|----------|-------------|
| **Scripture order** (default) | `sort_key` narrative sequence | Linked **Scripture references** only — no raw sort keys or astronomical years |
| **Traditional dates** | `start_year` (ISO astronomical) | BCE/CE via `historicalDate.ts`; `c.` when approximate; traditional attribution in UI notes |

Shared formatting: `formatAstronomicalYear` (`-4003` → `4004 BCE`, `0` → `1 BCE`). Calendar-day sources retain `start_date_raw` on event profiles.

Durations: Theographic tokens such as `7D` / `930Y` are rendered as readable phrases (`7 days`, `930 years`) in the list.

## Filtering

- Historical period buckets (`historical_periods`) — each event has `period_id` assigned from Jones `start_year` (and Pentecost `sort_key` for the church era).
- Period and text filters run **in the database before** the result limit.
- Period chips show live counts from the reference corpus.

## Non-goals

- No harmonized “single timeline” merging Jones events with TSK verse years.
- No decorative equal-width bars implying false chronological scale in scripture-order mode.