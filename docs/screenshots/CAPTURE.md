# Screenshot capture guide

**Do not use your personal workspace.** Demo data is fictional and isolated from Application Support.

## Launch populated demo (recommended)

From the repository root, with a packaged app at `release/0.4.0-beta.1/Versefolio.app`:

```bash
npm run demo
```

This command:

1. Verifies the packaged `.app` exists (`npm run package:app` if missing).
2. Creates or reuses `fixtures/demo-workspace/.app-data/` (gitignored, marker file protected).
3. Seeds Spaces, notes, captures, tags, and highlights via `seed_demo_workspace`.
4. Launches **`Versefolio.app/Contents/MacOS/versefolio`** directly with `VERSEFOLIO_APP_DATA_DIR` (macOS `open` does **not** propagate env vars and may attach to an existing personal instance).

You should see a top **DEMO WORKSPACE** banner and the sidebar badge **DEMO WORKSPACE — fictional content only**. Library & diagnostics lists `workspace_path` and `reference_path` under the demo directory.

**Quit Versefolio** opened from Finder or a previous session before capturing, or confirm the banner path points at `fixtures/demo-workspace/.app-data`.

Reset demo data only:

```bash
npm run demo:reset
```

## Auditing captures

Before committing PNGs under `docs/screenshots/`:

- No personal Space names or note titles from real studies
- No `/Users/…` paths in window chrome (demo path is acceptable if intentional)
- No private email or account names
- Fictional content only (seed script is the source of truth)

## Suggested shots

| Filename | View | Notes |
|----------|------|--------|
| `reader.png` | Scripture | Hebrews or John with highlights |
| `search.png` | Advanced search | Query with filters |
| `lexicon.png` | Strong's inspector | H7225 or G26 |
| `interlinear.png` | OL interlinear | Genesis 1 or John 1 |
| `spaces.png` | Nested Spaces | **Biblical Studies** tree |
| `notes-markdown.png` | Note editor | Standalone note with `vf:` link |
| `explorer.png` | Bible Explorer | Person or place profile |
| `map.png` | Biblical Atlas | Biblical world preset, labels, legend, Dothan selected |
| `map-israel.png` | Biblical Atlas | Israel & Judah preset, clustering resolved |
| `timeline.png` | Biblical timeline | Event selection |
| `knowledge.png` | My Knowledge | Search across demo notes |

GUI capture was **not** performed in the publication prep agent environment. Add PNGs locally; list filenames in `docs/screenshots/README.md`.