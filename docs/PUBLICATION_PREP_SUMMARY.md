# Publication preparation summary (2026-12-14)

Base commit before this pass: `7435013`. Feature freeze in effect; version remains `0.4.0-beta.1`.

## 1. Git history audit

See `docs/GIT_HISTORY_AUDIT.md`. **No rewrite performed.**

- **Found:** ~195 MiB `scripture.sqlite.pre-repair` + SQLite journal blobs in history (corpus tooling artifacts).
- **Not found:** `workspace.sqlite`, LSG JSONL data, credentials, personal paths in committed sources.

## 2. Privacy and redistribution

- Personal workspace is gitignored and absent from release `.app` (only bundled `scripture.sqlite`, `reference.sqlite`, `demo-verses.json`).
- LSG Strong’s annotations remain **out** of public redistribution (`docs/LSG_STRONGS_ANNOTATIONS.md`).
- Release binary may leak **developer machine paths** in strings — see blockers.

## 3. Recommended application license

**Apache-2.0** or **MIT** — comparison in `docs/APPLICATION_LICENSE_OPTIONS.md`. **User approval required** before adding `LICENSE`.

## 4. README and documentation

Added/updated: `README.md`, `THIRD_PARTY_NOTICES.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`, `docs/DATA_LICENSING.md`, `docs/REPRODUCIBLE_BUILDS.md`, `docs/BRANDING.md`, `docs/PUBLICATION_BLOCKERS.md`, release notes, screenshot guides, demo workspace fixture.

## 5. Screenshots

**Not captured** in agent environment. Instructions: `docs/screenshots/CAPTURE.md`, content: `fixtures/demo-workspace/README.md`.

## 6. Reproducible build results (this session)

- `npm test` — pass
- `npm run verify:corpus` / `verify:reference` — pass
- Full clean-clone corpus rebuild **not** re-executed (documented workflow in `docs/REPRODUCIBLE_BUILDS.md`)
- `SOURCE_MANIFEST.json` — commit SHAs recorded for Theographic, geocoding, TIPNR

## 7. Release artifact audit (`release/0.4.0-beta.1/Versefolio.app`)

| Check | Result |
|-------|--------|
| Personal workspace / notes | Absent |
| LSG JSONL / private annotations | Absent |
| Required DBs | `scripture.sqlite`, `reference.sqlite` present |
| Extra dev binaries in `MacOS/` | **Present** (build_corpus, extract_lsg_strong_jsonl, …) |
| THIRD_PARTY_NOTICES in bundle | **Absent** |
| Signing | **Adhoc** only; not notarized |

## 8. Publication blockers

Full list: `docs/PUBLICATION_BLOCKERS.md`. Requires user approval: **history rewrite**, **app license**, **signing**, optional packaging hardening.

## 9. Automated tests

`cargo test` not re-run in full this sub-pass; prior full run green. `npm test` + verify commands re-run during prep.