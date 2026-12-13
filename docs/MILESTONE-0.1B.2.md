# Milestone 0.1B.2 — Scripture integrity & corpus upgrade

**Branch:** `feature/full-corpus-search` (local)  
**Parent:** `72f1a58` (0.1B.1)  
**Tag:** `v0.1.0-corpus-stable`  
**Manual GUI acceptance:** still **pending**

## Delivered

### A1 USFM parsing

- Nesting-aware inline parser (`usfm_strip.rs`); regression tests including LSG John 3:16 fragment.
- Build-time integrity gate: zero residual markup; LSG John 3:16 cross-ref leak test.
- Audit write-up: `docs/CORPUS_AUDIT-0.1B.2.md`.

### A2 Corpus replacement

- `import_manifest.fixture_sha256` now fingerprints **all canonical USFM SHA-256s**.
- `corpus/manifest.rs` + upgrade path for **demo→full** and **full→full** when parser version or fingerprint differs.
- Tests: `tests/corpus_full_upgrade.rs`, `tests/corpus_upgrade.rs`.

### A3 Search verification

- Vocabulary fuzzy suggestions use **head-prefix** candidate pull so typos like `Melchisedk` / `melchisedk` resolve to corpus `melchisedek`.
- Integration expectations: Melchisedk, Nebucadnetzar, lisedek, Elisee, Habakuk (`tests/corpus_integration.rs`).

## Phase A gate

| Requirement | Status |
| --- | --- |
| Zero residual USFM in display text | **pass** (build fails otherwise) |
| John 3:16 / no Scripture corruption | **pass** (spot checks) |
| Canonical coverage | **pass** (66/66, counts unchanged) |
| Full→full upgrade test | **pass** |
| Workspace backup test | **pass** |
| `cargo test` / `npm test` | **pass** |

## Builds

```bash
npm run build:corpus
cd src-tauri && cargo test
npm test && npm run build
npm run tauri build
```