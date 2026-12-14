# Screenshot capture guide

**Do not use your personal workspace.** Use a dedicated app data directory and fictional content from `fixtures/demo-workspace/README.md`.

## Isolated app data (macOS)

```bash
chmod +x fixtures/demo-workspace/launch-demo.sh
./fixtures/demo-workspace/launch-demo.sh
# Uses VERSEFOLIO_APP_DATA_DIR — does not modify your default Application Support folder.
```

Or manually:

```bash
export VERSEFOLIO_APP_DATA_DIR="$(mktemp -d -t versefolio-demo)"
open release/0.4.0-beta.1/Versefolio.app
```

Populate demo Spaces **before** capture (see demo workspace README).

## Scenes

| File | Scene | Steps |
|------|-------|-------|
| `reader-bsb.png` | Scripture reader | John 3, BSB, dark theme |
| `reader-lsg.png` | French edition | Same chapter, LSG1910 |
| `search-advanced.png` | Search | Query with filters + suggestions |
| `lexicon-strong.png` | Strong's inspector | Open H7225 or G26 from reader |
| `interlinear.png` | Hebrew/Greek row | Genesis 1:1 or John 1:1 with OL panel |
| `spaces-nested.png` | Nested Spaces | Demo tree with fictional notes |
| `notes-markdown.png` | Note editor | Standalone note with `vf:` link |
| `explorer-person.png` | Biblical person | Abraham or Paul profile |
| `explorer-map.png` | Offline map | Jerusalem/Dothan marker, zoomed |
| `explorer-timeline.png` | Timeline | Event list with year disclaimer |
| `knowledge-search.png` | My Knowledge | Search hitting note + capture |

## Audit before commit

- No real names, emails, or study topics from personal life
- No window titles revealing home paths
- Crop OS menu bar if it shows account name
- Light + dark variants optional (`reader-*-light.png`)

## Automation status

GUI capture was **not** performed in the publication prep session (no verified screen-recording permissions in agent environment). Add PNGs under `docs/screenshots/` when captured locally; update `docs/screenshots/README.md` with filenames.