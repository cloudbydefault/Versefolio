# Reference entity counts (0.4.0-beta.1)

## Why the delivery report showed 31,340 “people”

Theographic `People.csv` import was correct in the database, but **`build_reference` reporting was wrong**. `import_people_csv` incremented its return value once per person **and** once per person–verse association (`insert_verse_refs`), so the build log echoed roughly **people + associations** (~3,068 + ~28,272 ≈ 31,340).

**Fix:** import stats now return unique people separately from verse-association counts. `reference_diagnostics` exposes an `entity_breakdown` with distinct datasets.

## Pinned Theographic source vs upstream README

Upstream README ([theographic-bible-metadata](https://github.com/robertrouse/theographic-bible-metadata)) quotes rounded inventory figures. At the pinned **`master`** CSV drop acquired 2026-12-14:

| Concept | Upstream README | Versefolio import (distinct IDs) | Notes |
|--------|----------------:|---------------------------------:|-------|
| People | 3,067 | **3,068** `source_person_id` | CSV has 3,409 unique `personID` values in rows, but import skips empty IDs; 3,068 unique persisted persons/groups rows with `entity_kind` person/ambiguous |
| People groups | 23 | **23** | `PeopleGroups.csv` (now imported as `entity_kind=people_group`) |
| Events | 450 | **501** | `Events.csv` has 527 data rows; README count is stale vs current graph export |
| Places (Theographic) | — | **1,296** | Separate from OpenBible geocoding |

### Associations (not unique people)

| Metric | Count |
|--------|------:|
| Theographic `person_aliases` | 352 |
| TIPNR + Theographic aliases (total `person_aliases`) | ~2,903 after full build |
| Person–verse associations (`scripture_entity_refs` where `entity_kind=person`) | ~28,285 |
| Place–verse associations | (see diagnostics) |
| Event–verse associations | (see diagnostics) |

### Name disambiguation

Multiple distinct Theographic records share display names (e.g. **Mary**, **Joseph**, **James**, **Simon**). Each retains a unique `source_person_id` (e.g. `mary_1938` vs other Mary rows). Automated tests assert ≥5 distinct Mary records and ≥3 for Joseph/James/Simon.

## STEPBible TIPNR (separate dataset)

TIPNR identities are stored under `source_dataset='stepbible-tipnr'` with disambiguated Strong’s IDs, Hebrew/Greek forms, ESV-oriented aliases, and scripture associations parsed from `– Named` rows.

Typical build counts:

- **~3,144** people / groups in TIPNR person section  
- **~996** places in TIPNR place section  
- **0** rows in `entity_crosswalk` (no automatic merge with Theographic; conservative by design)

French Scripture aliases are **not** present in TIPNR; LSG person names remain corpus/display concerns, not merged into TIPNR aliases.