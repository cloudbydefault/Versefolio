# Milestone 0.4 — Bible Explorer & reference layer (in progress)

## Scope
- Rebuildable `reference.sqlite` (cross-references, Theographic entities, FTS search)
- Bible Explorer workspace (People, Places, Maps, Timeline, Search) via single sidebar entry
- Study Inspector: cross-references, people/places at verse (lazy)
- Space captures for `person` / `place` / `event` reference profiles (`workspace` schema v5)
- `vf:` markdown link navigation in note preview

## Frontend (0.4 integration)
- `src/api/client.ts` — reference Tauri commands
- `src/components/explorer/*` — explorer UI, map, profiles, inspector panels
- `useResearchTabs` — tab kinds `explorer`, `person`, `place`, `event`, `map`

## Backend
- `reference_*` commands in `src-tauri/src/commands/reference_cmds.rs`
- `spaces_add_reference_item` + `reference_kind` / `reference_entity_id` on `space_items`

## Not done / follow-up
- Version bump to 0.4 when corpus + UX sign-off complete
- Bundled `world-110m.json` map tiles (optional); current map uses geocoded place plot
- Rich relationship graphs between entities

## Verification
- `npm test`, `npm run build`
- Manual: verse selection → inspector cross-refs; explorer search → profile → add to Space