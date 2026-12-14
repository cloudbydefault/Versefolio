# Milestone 0.3 Phase B — manual acceptance checklist

Run with `npm run dev:stable` on `feature/full-corpus-search` after the Phase B completion checkpoint.

## Core Spaces workflow

- [ ] Truth and December26 Spaces present unchanged
- [ ] Nested Spaces: Biblical characters → Elisha → Dothan (center **Sub-Space** button or sidebar **New Sub-Space…**)
- [ ] Drag non-consecutive verses into Dothan
- [ ] Lexical capture + standalone note + **reorder** items (handles, drop line, ↑/↓ in item menu)
- [ ] Reorder persistence survives reload; failed save restores previous order (simulate offline if needed)
- [ ] Move/copy items (Alt-drag) and Spaces in sidebar
- [ ] Sidebar auto-scroll while dragging; collapsed Space expands on hover (~450ms)
- [ ] Invalid drop targets (e.g. parent into child) show clear feedback
- [ ] Escape cancels drag; drag handles avoid starting drag while selecting Scripture or editing notes
- [ ] Block moving parent into child

## Bulk and notes

- [ ] Multi-select items (Shift/Cmd); bulk tag and bulk remove with **Undo** toast
- [ ] Note references to passages/lexical; autosave when switching Space or center view
- [ ] Closing app with dirty note shows save guard (editor + shell flush attempt)

## Deletion and backup

- [ ] Safe Space deletion dialog: descendant counts, item counts, strategies (promote default, move contents, cascade)
- [ ] Cascade requires typing `DELETE`; cancellation leaves hierarchy intact
- [ ] Invalid move destination rejected with message
- [ ] Workspace backup + restore (temp path only for destructive test)
- [ ] After restore: Spaces tree, tags, items, inspector, selections refresh **without** manual app refresh
- [ ] Pending note flush before restore; no stale autosave after restore

## Phase A regression

- [ ] Scripture search and rendering unchanged
- [ ] French Strong's annotations and original-language modes
- [ ] Library diagnostics, annotation import, corpus fingerprint
- [ ] No dev watcher restart loop (`npm run tauri dev`)

## Automated coverage (engineering)

- `npm test`, `npm run build`, `cargo test`, `npm run tauri build` — see Phase B completion report in commit message / `docs/SPACES.md`.