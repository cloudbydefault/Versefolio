# Scripture and data sources

Versefolio milestone **0.1B.1** uses a **full Protestant canon** import for **BSB** and **LSG1910** (USFM → `scripture.sqlite`). A small **demo JSON fixture** remains for unit tests when the bundled corpus is absent.

## Bundled editions (release)

| Edition ID | Work | License (text) | Source |
|------------|------|----------------|--------|
| `BSB` | Berean Standard Bible | Public domain (publisher terms) | https://berean.bible/downloads.htm |
| `LSG1910` | Louis Segond 1910 | Public domain | https://ebible.org/Scriptures/details.php?id=fraLSG |

Importer records per-file SHA-256 in `source_files` / `import_manifest` at build time.

## Local USFM downloads

**Do not modify** files under `data/sources/usfm/` (gitignored).

### BSB — `data/sources/usfm/bsb_usfm/`

- **66** `\*.usfm` books (OSIS filenames, e.g. `JHN.usfm`).
- No Strong’s markers in source.
- Terms: https://berean.bible/terms.htm

### LSG1910 — `data/sources/usfm/fraLSG_usfm/`

- **66** canonical `\*-fraLSG.usfm` books + **4** supplementary files (`copr.htm`, `latin.css`, `keys.asc`, `signature.txt.asc`).
- Inline `\w …|strong="H|G…"` markers present in source; stripped from **display** text in the app DB.
- See **`docs/STRONGS_SOURCE_AUDIT.md`** — lexical tags are **not** shipped in the release bundle until annotation rights are documented.

## Build outputs

| Output | Committed | Purpose |
|--------|-----------|---------|
| `src-tauri/resources/scripture.sqlite` | No (local build) | Bundled corpus |
| `data/generated/lsg_strong_markup.jsonl` | No | Dev-only lossless Strong spans for 0.2 |

Build command: `npm run build:corpus`

## Planned additional sources

- **Original languages & lexicon (0.2+):** STEPBible-Data (CC BY 4.0) — https://github.com/STEPBible/STEPBible-Data  
  Annotations (lexicon, Strong, morphology witnesses) are CC BY; they do **not** grant NA28 text redistribution rights.
- **Greek NT display text (0.2+):** SBL Greek New Testament (CC BY 4.0) — https://github.com/Faithlife/SBLGNT and https://sblgnt.com/license/  
  See `docs/GREEK_EDITIONS.md` and `data/sources/sblgnt/ACQUISITION.json`.

Independent Strong’s concordance data may require separate licensing; do not assume USFM `strong=` attributes are public domain.