# Milestone 0.1A.1 — Premium UI foundation

## Summary

Refactored the frontend into a design system and macOS-oriented three-pane shell while **preserving all Rust commands, database behavior, migrations, and tests**. Spaces remain visible in the sidebar for drag-and-drop during search and reading. Demo corpus status is subtle in the sidebar plus detailed in **Library & diagnostics**.

**Git checkpoint:** commit `41d8f84` — `checkpoint: Milestone 0.1A functional baseline`.

## Changed / new components

| Area | Files |
|------|--------|
| Design tokens & layout | `src/styles/tokens.css`, `base.css`, `components.css`, `app.css` |
| UI primitives | `src/components/ui/index.tsx` |
| Shell | `src/components/shell/AppShell.tsx`, `Sidebar.tsx`, `CenterWorkspace.tsx`, `StudyInspector.tsx`, `LibraryFooter.tsx`, `AboutPanel.tsx`, `CreateSpaceDialog.tsx`, `SpaceContextMenu.tsx`, `ToastHost.tsx` |
| Reader / selection | `src/components/reader/ScriptureReader.tsx`, `SelectionToolbar.tsx` |
| State hooks | `src/hooks/useVersefolioApp.ts`, `useTheme.ts`, `useReadingSettings.ts` |
| Utilities | `src/lib/highlight.tsx`, `drag.ts`, `scriptDirection.ts` |
| Entry | `src/App.tsx`, `src/main.tsx` (fonts) |
| Tauri window | `src-tauri/tauri.conf.json` (overlay title bar) |
| Docs / policy | `docs/SOURCES.md`, `docs/FONTS.md`, `docs/ARCHITECTURE.md`, `data/sources/README.md`, `.gitignore` |

## Screenshots

Not captured in CI/agent environment (Computer Use permissions). See `docs/screenshots/README.md`.

## Test results

| Command | Result |
|---------|--------|
| `cd src-tauri && cargo test` | 4 passed |
| `npm run test` | 7 passed |
| `npm run build` | Success |
| `npm run tauri build` | Success (Versefolio.app + dmg) |

## Known limitations

- No fake search suggestions/filters (placeholder only until 0.1B).
- USFM on disk is documented but not imported.
- Screenshots not attached (permissions).
- Section headings in reader are not shown (fixture has no heading rows in SQLite).
- Theme/inspector/panel sizes: layout auto-saved via `react-resizable-panels` `autoSaveId`; inspector collapsed state in `localStorage`.

## Git status

Run `git status` — 0.1A.1 changes are uncommitted pending review (per project rules).