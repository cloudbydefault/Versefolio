# Versefolio

Local-first Scripture research workspace for macOS (Apple Silicon first). Milestone **0.1B.1** ships a **full offline BSB + LSG 1910** corpus (USFM import), advanced search with suggestions, verse-level navigation, safe corpus upgrade, and integrity tooling. The demo JSON fixture remains for tests and dev fallback.

## Prerequisites

- Node.js 20+ and npm
- Rust (stable) and Cargo
- Xcode command-line tools / Xcode (for linking the macOS app)

## Install dependencies

```bash
npm install
```

## Development

```bash
npm run tauri dev
```

## Corpus build (required before release)

Place USFM trees under `data/sources/usfm/` (see `docs/SOURCES.md`), then:

```bash
npm run build:corpus
```

This writes `src-tauri/resources/scripture.sqlite`, which release builds bundle into the app.

## Production build

```bash
npm run tauri build
```

The `.app` bundle is produced under `src-tauri/target/release/bundle/macos/`.

## Tests and checks

```bash
cd src-tauri && cargo test
npm run test
npm run build
```

## Data locations

After first launch, databases are stored separately:

- `scripture.sqlite` — corpus (bundled full Bible on install; demo only if no bundle)
- `workspace.sqlite` — your Spaces, notes, tags

Paths are shown in the in-app demo banner via `get_init_status` (application data directory).

## Documentation

- Product brief: `docs/PROJECT.md`
- Sources and licensing: `docs/SOURCES.md`
- Architecture: `docs/ARCHITECTURE.md`
- Migrations: `docs/MIGRATIONS.md`
- Milestone 0.1B report: `docs/MILESTONE-0.1B.md`
- Milestone 0.1B.1 report: `docs/MILESTONE-0.1B.1.md`
- Search behavior: `docs/SEARCH.md`
- Benchmarks: `docs/BENCHMARKS.md`
- Strong’s USFM audit: `docs/STRONGS_SOURCE_AUDIT.md`

## Manual smoke checklist (macOS)

See `docs/MANUAL_ACCEPTANCE.md`.