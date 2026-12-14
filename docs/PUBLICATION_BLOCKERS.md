# Publication blockers (before GitHub / 1.0.0)

Items before a public release. Version remains `0.4.0-beta.1` until accepted.

| # | Blocker | Severity | Status (2026-12-14) |
|---|---------|----------|---------------------|
| 1 | **Git history** ~195 MiB `pre-repair` blob in **original** repo | High | **Mitigated:** sanitized copy at `~/Developer/Versefolio-Public` (~1M `.git`). Publish **public** clone only. |
| 2 | **Application license** | High | **Resolved:** MIT (cloudbydefault, 2026). |
| 3 | **macOS signing / notarization** | High (distribution) | **Open:** adhoc-signed local builds only; not notarized. |
| 4 | **Developer paths in release binary** | Medium | **Mitigated:** no project-tree `CARGO_MANIFEST_DIR` fallback in release; `.cargo/registry` paths may remain. |
| 5 | **Extra CLI binaries in `.app`** | Medium | **Resolved:** `dev-tools` feature gate. |
| 6 | **Attribution in app bundle** | Medium | **Resolved:** legal files in Tauri resources. |
| 7 | **Immutable source pins** | Medium | Partial — `SOURCE_MANIFEST.json` + `acquire-reference.sh`; maintainer archival discipline. |
| 8 | **USFM BSB/LSG pins** | Medium | Partial — `USFM_ACQUISITION.json` (tree tar SHA); upstream archive SHA when verified. |
| 9 | **Screenshots** | Low | **Open** — `docs/screenshots/CAPTURE.md`. |
| 10 | **Fresh-clone reproducibility** | Medium | **Partial** — full pipeline verified from `Versefolio-Public` with staged sources; repeat with network-only acquire recommended. |
| 11 | **Manual acceptance** | Gate for 1.0.0 | **Open** — `docs/MANUAL-ACCEPTANCE-0.4.md`. |
| 12 | **Theographic CC BY-SA** | Legal review | **Open** — notices + `docs/LICENSING_MATRIX.md`; not professional legal clearance. |
| 13 | **User push authorization** | High | **Open** — no remote created/pushed. |

**Excluded by design:** LSG Strong’s annotation JSONL in public builds — `docs/LSG_STRONGS_ANNOTATIONS.md`.

Consolidated report: `docs/PUBLICATION_TECHNICAL_DELIVERY.md`.