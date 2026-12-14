# Reference data architecture (summary)

## Databases
- **`scripture.sqlite`** — immutable translation/OL text (rebuildable from corpus pipeline).
- **`reference.sqlite`** — schema v2: OpenBible xrefs, Theographic + STEPBible TIPNR people/places, `entity_crosswalk` (empty until manual links), `reference_search_fts`.
- **`workspace.sqlite`** — user Spaces; schema v5 adds `reference_kind` + `reference_entity_id` on `space_items` for captured explorer profiles.

## Tauri surface (read-only reference)
| Command | Purpose |
|---------|---------|
| `reference_cross_references` | Outgoing xref page with optional display text |
| `reference_cross_references_incoming` | Incoming xrefs |
| `reference_entities_at_verse` | People/places/events tagged on a verse |
| `reference_explorer_search` | FTS across entity kinds |
| `reference_entity_browse` | Alphabetical browse or filtered search per kind |
| `reference_person_detail` / `place` / `event` | Profile + scripture refs |
| `reference_places_map_points` | Lat/lon for offline map |
| `reference_timeline_*` | Historical periods + dated events |
| `reference_diagnostics` | Row counts and source attribution |

## Frontend
- Single **Bible Explorer** sidebar route; sub-navigation inside the center workspace.
- **Research tabs** can pin person/place/event/map profiles alongside scripture and Spaces.
- Inspector loads reference panels lazily on verse selection only.

See `src-tauri/src/reference_data/` for import, schema, and queries.