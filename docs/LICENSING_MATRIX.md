# Licensing matrix

This is an engineering attribution inventory, **not legal advice**.

## Application (Versefolio)

| Component | License | Notes |
|-----------|---------|--------|
| Versefolio source code | **MIT** (`LICENSE`) | Copyright cloudbydefault, 2026 |
| Does **not** apply to | Bundled Scripture, lexicon, reference DBs, map data | See rows below |

## Bundled in release `.app` after local build

| Asset | License | Attribution / file |
|-------|---------|-------------------|
| BSB text in `scripture.sqlite` | PD (terms) | Berean Bible |
| LSG1910 text | PD | Segond 1910 / eBible |
| STEPBible OL + lexicon | CC BY 4.0 | `ACQUISITION.json` (stepbible) |
| SBLGNT Greek witness | CC BY 4.0 | sblgnt.com |
| OpenBible xrefs + geocoding | CC BY 4.0 | OpenBible.info |
| Theographic people/places/events | **CC BY-SA 4.0** | Adapted SQLite import; preserve attribution; ShareAlike on adaptations |
| STEPBible TIPNR | CC BY 4.0 | STEPBible.org |
| Natural Earth map vectors | Public domain | `public/map/ATTRIBUTION.md` |
| npm fonts | SIL OFL 1.1 | `@fontsource/*` |

## Theographic (CC BY-SA 4.0)

| Item | Detail |
|------|--------|
| Source | `https://github.com/robertrouse/theographic-bible-metadata` @ pin in `SOURCE_MANIFEST.json` |
| Imported | CSV → `reference.sqlite` tables (`biblical_people`, `biblical_places`, `biblical_events`, associations) |
| Transformation | Normalized IDs, verse ref parsing, FTS index; chronology fields retain Theographic model |
| Redistribution | Shipped only inside **built** `reference.sqlite` in the app bundle, not raw CSV |
| ShareAlike | If you redistribute **adapted** Theographic-derived DB contents, comply with CC BY-SA 4.0 |

## Explicitly excluded from public redistribution

| Asset | Reason |
|-------|--------|
| `data/generated/lsg_strong_markup.jsonl` | LSG Strong overlay redistribution rights unverified |
| User `workspace.sqlite` | Personal data |
| Downloaded raw USFM/reference zips | Gitignored; acquire per scripts |

## Runtime notices in app bundle

`LICENSE`, `THIRD_PARTY_NOTICES.md`, `docs/DATA_LICENSING.md`, `public/map/ATTRIBUTION.md` (see `tauri.conf.json` resources).