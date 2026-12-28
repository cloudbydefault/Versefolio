# Versefolio

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**An offline-first Bible study and personal Scripture research workspace.**

Versefolio application **source code** is licensed under the [MIT License](LICENSE). Bundled Scripture, lexicon, reference, and map **datasets** remain under their respective licenses (see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [docs/LICENSING_MATRIX.md](docs/LICENSING_MATRIX.md)). The MIT license does not relicense third-party data.

Versefolio is a local-first desktop app for searching Scripture, reading multiple editions, studying original languages and Strong’s lexicon data, organizing personal research in nested Spaces, and exploring biblical people, places, events, maps, and timelines — without sending your notes or queries to the cloud.

**Current version:** `0.4.0-beta.2` (public beta). **Platform:** macOS Apple Silicon (primary); see [Supported platforms](#supported-platforms).

**Description:** Offline-first Bible research workspace for macOS — advanced Scripture search, original languages, Strong’s lexicon, personal research Spaces, biblical geography (Natural Earth atlas), and Jones/Theographic timeline — without cloud accounts or runtime network access.

Screenshots should be captured from the **isolated demo workspace** only (`npm run demo`, `docs/screenshots/CAPTURE.md`). Do not use personal study data in public images.

## Overview

Versefolio separates **immutable Scripture and reference corpora** from your **personal workspace**:

| Database | Contents | Shipped in app |
|----------|----------|----------------|
| `scripture.sqlite` | BSB + LSG1910 text, Hebrew/Greek witnesses, lexicon, morphology | Yes (after local build) |
| `reference.sqlite` | Cross-references, Theographic + TIPNR entities, geocoding, FTS | Yes (after local build) |
| `workspace.sqlite` | Your Spaces, notes, tags, highlights, captures | **Never** in Git or release bundle |

## Features

- **Reader** — Chapter navigation, multi-verse selection, edition switching (BSB / LSG1910), highlights
- **Search** — FTS5, phrase/prefix, fuzzy suggestions, Strong’s-aware queries, French/English reference parsing
- **Original languages** — Hebrew (TAHOT) and Greek (TAGNT / SBLGNT) with RTL; lexicon inspector (TBESH/TBESG)
- **Spaces** — Nested folders, drag-and-drop captures, move/copy/reorder, tags, standalone notes, `vf:` internal links
- **My Knowledge** — Search across notes, captures, and highlights in your workspace
- **Export & backup** — Markdown export, workspace backup/restore (your data stays local)
- **Bible Explorer** — People, places, events, cross-references, timeline, offline **Biblical Atlas** (Natural Earth 10m/110m, clustering, labels, regional presets)
- **Research tabs** — Pin scripture, Space, lexicon, and explorer profiles in one workspace

Optional **LSG Strong’s overlays** can be generated locally for development; they are **not** bundled for redistribution until rights are verified (`docs/LSG_STRONGS_ANNOTATIONS.md`).

## Supported editions and languages

| Edition | Language | In bundle |
|---------|----------|-----------|
| Berean Standard Bible (`BSB`) | English | Yes |
| Louis Segond 1910 (`LSG1910`) | French | Yes |
| TAHOT / TAGNT / SBLGNT | Hebrew / Greek | Lexicon & OL witnesses (not a full parallel UI for every verse) |

## Architecture

- **Frontend:** React, TypeScript, Vite
- **Shell:** Tauri 2 (Rust)
- **Storage:** SQLite (FTS5), rusqlite — foreign keys, versioned migrations
- **Docs:** `docs/ARCHITECTURE.md`, `docs/PROJECT.md`, `docs/REFERENCE_ARCHITECTURE.md`

```text
┌─────────────┐     ┌──────────────────┐     ┌─────────────────┐
│   React UI  │────▶│  Tauri commands  │────▶│ scripture.sqlite │
└─────────────┘     │  (typed SQL)     │     │ reference.sqlite │
                    └────────┬─────────┘     └─────────────────┘
                             │
                    ┌────────▼─────────┐
                    │ workspace.sqlite │  ← user-owned, app data dir
                    └──────────────────┘
```

## Installation

### From GitHub Releases (macOS Apple Silicon)

1. Open [Releases](https://github.com/cloudbydefault/Versefolio/releases) and download **`Versefolio_0.4.0-beta.2_macos_aarch64.app.zip`** (or the current pre-release ZIP).
2. Verify **SHA-256** using `SHA256SUMS.txt` from the same release (see `docs/RELEASE_NOTES-0.4.0-beta.2.md`).
3. Expand the ZIP and open `Versefolio.app`. This beta is **adhoc-signed and not notarized**. Use **Open** from the context menu on first launch, or **Privacy & Security → Open Anyway** when macOS offers it — do **not** disable Gatekeeper globally or strip quarantine. If macOS says the app is **“damaged”**, verify the checksum and re-download (beta.1 had a packaging signature defect fixed in beta.2).

If no binary asset is attached, build from source (below). Bundled Scripture and reference databases are **not** in Git; the release pipeline builds them from documented sources.

### Build from source

See [Development setup](#development-setup) and `docs/REPRODUCIBLE_BUILDS.md`. Local packages land under `release/` (gitignored) after `npm run package:app`.

## Development setup

```bash
npm install
npm run tauri dev
```

### Build Scripture and reference databases (required for full app)

```bash
# 1. Acquire USFM + STEPBible + SBLGNT per docs/SOURCES.md and scripts/
npm run build:corpus
# 2. Acquire reference sources per data/sources/reference/SOURCE_MANIFEST.json
npm run build:reference
```

Details: `docs/REPRODUCIBLE_BUILDS.md`, `docs/REFERENCE_SOURCES.md`.

### Tests and release package

```bash
cd src-tauri && cargo test
npm test
npm run verify:corpus && npm run verify:reference
npm run package:app
```

## Data privacy

- No telemetry or cloud account by default
- No network calls for Scripture, search, maps, or reference data at runtime
- Personal notes and Spaces live only in your application data directory
- Never commit `workspace.sqlite` or `data/generated/` to Git

## Licensing and attribution

- **Application source:** [MIT](LICENSE) (Copyright cloudbydefault, 2026)
- **Bundled data:** `THIRD_PARTY_NOTICES.md`, `docs/DATA_LICENSING.md`, `docs/LICENSING_MATRIX.md`, `docs/SOURCES.md`
- USFM acquisition pins: `data/sources/USFM_ACQUISITION.json`
- Theographic-derived content: **CC BY-SA 4.0** — respect ShareAlike when redistributing adapted reference data

## macOS distribution status

Local builds are **adhoc-signed** and **not notarized**. Apple Developer ID distribution is deferred. macOS may show an unidentified-developer warning; use signed builds from a trusted maintainer when available.

## Known limitations

- macOS-focused testing; Intel/macOS and other OS targets not verified
- 18 OpenBible cross-reference edges marked unresolved (cross-book ranges) — `docs/UNRESOLVED_CROSS_REFERENCES.md`
- Map shows modern physical geography, not ancient borders
- TIPNR and Theographic identities are not auto-merged
- **0.4.0-beta.2** ships **adhoc-signed**, **not notarized** macOS builds; Apple Developer ID + notarization are required for frictionless first-open without **Open Anyway**
- Release binaries bundle licensed datasets documented in `docs/DATA_LICENSING.md`; **LSG Strong’s JSONL overlays are not redistributed**
- Illustrated Scripture, printable books, and AI features remain **out of scope** for this beta (development frozen at `0.4.0-beta.1`)

## Contributing / security

- `CONTRIBUTING.md`
- `SECURITY.md`

## Documentation index

| Topic | Path |
|-------|------|
| Product brief | `docs/PROJECT.md` |
| Sources | `docs/SOURCES.md` |
| Migrations | `docs/MIGRATIONS.md` |
| Search | `docs/SEARCH.md` |
| Spaces | `docs/SPACES.md` |
| Manual acceptance (0.4) | `docs/MANUAL-ACCEPTANCE-0.4.md` |
| Publication blockers | `docs/PUBLICATION_BLOCKERS.md` |