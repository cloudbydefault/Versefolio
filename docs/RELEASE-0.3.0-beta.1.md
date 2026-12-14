# Versefolio 0.3.0-beta.1

Personal biblical knowledge workspace (Milestone 0.3 Phase C).

## Highlights

- Persistent **research tabs** with session restore and macOS shortcuts
- **My Knowledge** search across notes, Spaces, captures, tags, highlights
- **Verse highlights** (five-color palette) and Highlights view
- **Related Studies** backlinks in the inspector
- **Markdown / Obsidian-style export** for Spaces or full workspace
- Workspace schema **v4** with safe migration and backup/restore coverage

## Install (local build)

1. Ensure `src-tauri/resources/scripture.sqlite` exists (`npm run build:corpus` if missing).
2. `npm run package:app` — builds frontend and macOS `.app` / `.dmg` without rebuilding the corpus.
3. First launch runs workspace migration v3 → v4 when needed; a `.pre-migrate-*.sqlite` backup is written beside `workspace.sqlite`.

## Not in this release

- Cloud sync, AI, knowledge graphs, two-way Obsidian sync
- Public git release tag (pending manual GUI acceptance)

See `docs/MANUAL-ACCEPTANCE-0.3C.md` for the user checklist.