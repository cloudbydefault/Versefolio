# Changelog

All notable changes to the Versefolio **application** are documented here. Dataset pins and corpus rebuilds are recorded in `data/sources/*/ACQUISITION.json` and `SOURCE_MANIFEST.json`.

## [0.5.0](https://github.com/cloudbydefault/Versefolio/releases/tag/v0.5.0)

### Added
- **Prayer Journal** — sidebar entry, card dashboard, per-card prayers and dated journal (requests, notes, events, Scripture, thanksgiving, answered), search and filters, archive/restore.
- **Custom prayer themes** — reusable catalog in workspace DB (schema **v7**), manage dialog, export in backup/restore.
- **Journal Scripture editor** — natural references, corpus validation, per-edition passages.
- **Edition-aware navigation** — `vf:scripture` and saved `VerseRef` links honor the stored translation.
- **Automatic updates** — Tauri 2 updater (GitHub `updater-channel-beta` manifest), background check and **Check for updates** in Library & diagnostics; verified workspace backup before install.
- **Build provenance** — embedded git commit, frontend hash, UI marker (`prayer-journal-v4`) in diagnostics.

### Changed
- Workspace schema **v7** (prayer v6 + `prayer_custom_themes`); verified backup before v4/v6/v7 file migrations.
- macOS release: canonical `src-tauri/target`, post-`codesign` updater `.tar.gz`, ZIP/updater binary parity checks.

### Fixed
- Bundled Scripture and reference SQLite databases are immutable at runtime. Writable copies and SQLite sidecars stay in app data, preserving the macOS signature through use and updates.

### Packaging
- Bundle ID unchanged (`com.cloudbydefault.versefolio`); adhoc-signed, **not notarized** — **Open Anyway** workflow preserved (see `docs/RELEASE_NOTES-0.5.0.md`).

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