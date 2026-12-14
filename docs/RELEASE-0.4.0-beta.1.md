# Versefolio 0.4.0-beta.1

Complete Biblical Reference Library (Milestone 0.4).

## Includes

- Separate `reference.sqlite` (cross-references, people, places, events, FTS search)
- Bible Explorer (People, Places, Maps, Timeline, Search)
- Scripture inspector cross-references and verse-linked entities
- Workspace reference captures (person / place / event) with backup + export hooks
- `npm run build:reference` and `npm run verify:reference`

## Build

1. Acquire sources under `data/sources/reference/` (see `SOURCE_MANIFEST.json`)
2. `npm run build:reference`
3. `npm run package:app` (corpus + reference verification, no rebuild)

## Not distributed publicly until user approval. No GitHub release tag yet.