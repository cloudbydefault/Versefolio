# Biblical timeline

Events and people dates come from bundled **Theographic** data (Jones traditional chronology for events/people). Verse-level **TSK/Ussher `yearNum`** is a separate model — see `docs/CHRONOLOGY_AUDIT.md`.

## UI modes (Explorer → Timeline)

| Mode | Ordering | Dates shown |
|------|----------|-------------|
| **Scripture order** (default) | `sort_key` narrative sequence | Sort key only — does not impose absolute dates on uncertain early events |
| **Traditional dates** | `start_year` (ISO astronomical) | BCE/CE via `historicalDate.ts` |

Shared formatting: `formatAstronomicalYear` (`-4003` → `4004 BCE`, `0` → `1 BCE`). Calendar-day sources retain `start_date_raw` on event profiles.

## Filtering

- Historical period buckets (`historical_periods`)
- Text search (title, predecessor, part-of)

## Non-goals

- No harmonized “single timeline” merging Jones events with TSK verse years.
- No decorative equal-width bars implying false chronological scale in scripture-order mode.