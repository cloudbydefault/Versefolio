# Publication blockers (before GitHub / 1.0.0)

Items that need **user decision** or follow-up work before a public release. Version remains `0.4.0-beta.1` until accepted.

| # | Blocker | Severity |
|---|---------|----------|
| 1 | **Git history** contains ~195 MiB `scripture.sqlite.pre-repair` blob — rewrite recommended (`docs/GIT_HISTORY_AUDIT.md`) | High |
| 2 | **Application license** not chosen — see `docs/APPLICATION_LICENSE_OPTIONS.md` | High |
| 3 | **macOS signing / notarization** — current `.app` is **adhoc** linker-signed, not notarized | High (distribution) |
| 4 | **Developer paths in release binary** — `env!(CARGO_MANIFEST_DIR)` fallback strings visible in `strings versefolio` on builds from a dev tree | Medium |
| 5 | **Extra CLI binaries** in `.app/Contents/MacOS/` (`build_corpus`, `extract_lsg_strong_jsonl`, etc.) — unnecessary for end users | Medium |
| 6 | **Attribution in app bundle** — no `THIRD_PARTY_NOTICES` file inside `.app`; in-app About links to docs only | Medium |
| 7 | **Immutable source pins** — `SOURCE_MANIFEST.json` updated with commit SHAs; maintainers must archive zip/tar per pin when acquiring | Medium |
| 8 | **USFM BSB/LSG pins** — no `ACQUISITION.json` with commit/archive for ebible USFM trees (manual download + SHA at build) | Medium |
| 9 | **Screenshots** — none committed; capture per `docs/screenshots/CAPTURE.md` | Low (marketing) |
| 10 | **Fresh-clone reproducibility** — not re-run end-to-end in a clean temp dir this session (documented in `docs/REPRODUCIBLE_BUILDS.md`) | Medium (verify) |
| 11 | **Manual acceptance** — `docs/MANUAL-ACCEPTANCE-0.4.md` not signed off | Gate for 1.0.0 |
| 12 | **Theographic CC BY-SA** — adaptations/redistributions may require ShareAlike compliance in shipped DB/docs | Legal review |

**Explicitly excluded (by design):** LSG Strong’s annotation JSONL in public builds — rights unverified (`docs/LSG_STRONGS_ANNOTATIONS.md`).