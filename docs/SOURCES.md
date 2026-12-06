# Scripture and data sources

Versefolio milestone **0.1A** ships a **demo fixture corpus only** (`fixtures/corpus/demo-verses.json`). It is not a complete Bible and must not be presented as production corpus coverage.

## Demo fixture verses (0.1A)

| Edition ID | Work | License | Source documentation |
|------------|------|---------|----------------------|
| `BSB` | Berean Standard Bible (subset) | Public domain (per publisher terms) | https://berean.bible/terms.htm |
| `LSG1910` | Louis Segond 1910 (subset) | Public domain text | https://ebible.org/Scriptures/details.php?id=fraLSG |

Fixture rows are labeled in JSON with `attribution` notes. Before milestone **0.1B**, verify each verse string against publisher files and record SHA-256 of imported sources in `import_manifest`.

## Planned full corpus (not in 0.1A)

- **English:** Berean Standard Bible — https://berean.bible/downloads.htm
- **French:** Louis Segond 1910 — https://ebible.org/Scriptures/details.php?id=fraLSG
- **Original languages & lexicon (0.2+):** STEPBible-Data (CC BY 4.0) — https://github.com/STEPBible/STEPBible-Data

No Strong's overlays, morphology, or original-language text are included in 0.1A.