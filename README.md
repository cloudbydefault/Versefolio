# Versefolio

Local-first Scripture research workspace for macOS (Apple Silicon first). Milestone **0.1A** provides Search, Reader, and Spaces on a **demo fixture corpus** — not a complete Bible.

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

- `scripture.sqlite` — corpus (rebuildable; demo seed in 0.1A)
- `workspace.sqlite` — your Spaces, notes, tags

Paths are shown in the in-app demo banner via `get_init_status` (application data directory).

## Documentation

- Product brief: `docs/PROJECT.md`
- Sources and licensing: `docs/SOURCES.md`
- Architecture: `docs/ARCHITECTURE.md`
- Migrations: `docs/MIGRATIONS.md`

## Manual smoke checklist (macOS)

See `docs/MANUAL_ACCEPTANCE.md`.