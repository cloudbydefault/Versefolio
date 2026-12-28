# Changelog

All notable changes to the Versefolio **application** are documented here. Dataset pins and corpus rebuilds are recorded in `data/sources/*/ACQUISITION.json` and `SOURCE_MANIFEST.json`.

## [0.4.0-beta.2] — 2025-12-27

### Fixed
- macOS release ZIP: post-build ad hoc `codesign` seals bundle resources so Gatekeeper no longer reports “damaged” on download (v0.4.0-beta.1 used linker signing only).

### Packaging
- `npm run package:macos:release` — build, sign finalized `.app`, zip with `ditto`, verify signature after extraction.

## [0.4.0-beta.1] — 2025-12-14

### Added
- Separate `reference.sqlite` (cross-references, Theographic, TIPNR, geocoding, explorer FTS)
- Bible Explorer: people, places, events, timeline, offline map (Natural Earth basemap)
- Workspace schema v5 reference captures (`reference_kind`, `reference_entity_id`)
- `build:reference`, `verify:reference`, reference diagnostics with entity breakdown

### Fixed
- Theographic import/build stats (people vs verse-association counts)
- People groups import; Mary/Joseph/James/Simon disambiguation tests

### Documentation
- Entity counts, unresolved xrefs, offline maps, manual acceptance checklist

## [0.3.x] — 2025

### Added
- Nested Spaces, hierarchy, move/copy/reorder, standalone notes
- Workspace knowledge search, verse highlights, markdown export, backup/restore
- Research tabs and Phase C acceptance tooling

## [0.2.x] — 2025

### Added
- STEPBible Hebrew/Greek import, Strong’s lexicon, SBLGNT witness
- LSG Strong’s overlay tooling (local-only; redistribution unverified)
- Versification mappings (TVTMS), Greek alignment pipeline

## [0.1.x] — 2025

### Added
- Tauri + React scaffold, BSB/LSG1910 full corpus import, FTS search, Spaces capture
- Demo fixture for tests; corpus upgrade and integrity tooling

## [Unreleased] — public release preparation

- Publication docs, third-party notices, git history audit, reproducible build guide
- Application license selection pending
- Target version **1.0.0** after user acceptance (not yet tagged)