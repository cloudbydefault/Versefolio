# Versefolio — contributor instructions

Versefolio is an offline, local-first Scripture research workspace, not a devotional feed. Search, Reader, and Spaces are equal first-class features. Read `docs/PROJECT.md` before changing architecture. Keep source Scripture immutable, preserve personal study data, and do not invent biblical text, lexicon definitions, alignments or edition provenance.

## Engineering rules
- macOS Apple Silicon first; Tauri 2, React + TypeScript + Vite, Rust backend, bundled SQLite via rusqlite with FTS5. Keep frontend behind typed repository/service interfaces. Use stable dependencies, lockfiles, narrow Tauri commands and parameterized SQL.
- Separate rebuildable `scripture.sqlite` from user-owned `workspace.sqlite` under the application data directory. Enable foreign keys; migrations must preserve user data. Never overwrite workspace on upgrade, import or reset of corpus. No telemetry, runtime network, API keys or cloud account by default.
- Canonical references use OSIS book IDs plus chapter/verse, with explicit edition and versification identifiers and mappings for exceptions. Preserve source-specific verse labels and word ordering. Never silently equate different versifications.
- Original text and display text must be retained separately from normalized search keys. Hebrew RTL and Greek accents must be preserved. Strong IDs include namespace and extended IDs; never drop suffixes or invent one-to-one translation alignment.
- Use safe query construction, ranked results, bounded pagination, and test fixtures distinct from production data. No arbitrary SQL from UI. Use semantic accessible controls, keyboard equivalents for drag-and-drop, and explicit error states.
- Maintain README, docs/SOURCES.md, architecture decisions, migration history, and automated tests. No personal data in Git, no commits/pushes without user instruction. Report actual test commands and outcomes; distinguish fixtures from imported corpus and goals from measured performance.
