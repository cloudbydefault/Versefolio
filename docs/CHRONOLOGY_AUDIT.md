# Chronology audit — Theographic import (0.4.0-beta.1)

Reference fingerprint: `0.4.0-beta.1-timeline-periods-1`  
Schema: reference v4 (`biblical_events.period_id` backfilled from Jones years)

## Source model

| Field / model | Convention | Provenance |
|---------------|------------|------------|
| Events `startDate` (People/Events Jones set) | ISO **astronomical** years (`-4003` → **4004 BCE**, `0` → **1 BCE**, no user-facing year 0) | [Theographic chronology doc](https://github.com/robertrouse/theographic-bible-metadata/blob/master/docs/chronology-and-dates.md) |
| People `birth` / `death` | Same ISO astronomical years | Jones / Appendix F |
| Verse `yearNum` (TSK) | Ussher-derived verse chronology | **Separate** from Jones events — do not merge |
| `minYear` / `maxYear` on people | Verse occurrence ranges | **Not** lifespans |

## Import corrections (this release)

1. **`parse_start_date`** — Calendar-shaped rows (e.g. `0030-04-04` for Crucifixion) now map to astronomical year `30` with `date_precision=calendar_day`. Previously integer-only parsing left `start_year` NULL.
2. **Shared formatter** — `src/lib/historicalDate.ts` and Rust `format_astronomical_year` replace `Math.abs` BCE labels (Aaron death `-1699` → **1700 BCE**, not 1699 BCE).
3. **Preserved source fields** — `start_date_raw`, `sort_key`, `duration_label`, `predecessor_title`, `part_of_title`, `chronology_model=jones_traditional`.
4. **Timeline modes** — Scripture narrative order (`sort_key`, default) vs traditional dates (`start_year`).

## Event audit (Theographic `biblical_events`)

| Metric | Count |
|--------|------:|
| Total events | 501 |
| `start_year` populated | 501 |
| `sort_key` populated | 501 |
| `period_id` populated | 501 |
| Unknown `start_year` | 0 |
| Calendar-day precision | 50 |

### Period counts (Explorer filters)

| Period id | Events |
|-----------|-------:|
| creation | 67 |
| patriarchs | 57 |
| exodus | 8 |
| judges | 23 |
| united | 8 |
| divided | 77 |
| exile | 58 |
| jesus | 124 |
| church | 79 |

NT church era uses astronomical year `30` with `sort_key` ≥ Pentecost threshold (`30.44002`).

## Anchor checks (Jones source, not independent history)

| Event | Astronomical | Display |
|-------|-------------:|---------|
| Creation | -4003 | 4004 BCE |
| Crucifixion | 30 (`0030-04-04`) | 30 CE |
| Aaron death | -1699 | 1700 BCE |

Automated: `src-tauri/tests/chronology_audit.rs` (`theographic_anchor_years_after_build`).

## Display semantics (UI)

| Kind | Treatment |
|------|-----------|
| Jones / Theographic `start_year` | Traditional mode; `c.` prefix when `date_precision` is `approximate_year` or `unknown` |
| Scripture narrative | Scripture-order mode; primary Scripture refs in the date column — no raw `sort_key` decimals |
| Verse `yearNum` (TSK) | Not merged into event timeline; documented disagreement (e.g. Pentecost vs Acts 2) |
| Disputed Jones anchors | Shown as **source chronology**, not independent historical proof |

## Known disagreements / limitations

- **Pentecost (Acts 2)** — Verse `yearNum` (TSK/Ussher) and Jones event dating can differ; UI must not imply a single harmonized system.
- **Early Genesis** — Scripture-order mode avoids presenting uncertain absolute dates as facts; traditional mode labels Jones approximations explicitly.
- **Verse chronology** — Not surfaced on the main timeline in this release; reserved for future “verse years” mode.

## Rebuild

`npm run build:reference` — updates bundled `src-tauri/resources/reference.sqlite` only (not user workspace).