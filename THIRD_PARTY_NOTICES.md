# Third-party notices

Versefolio **application source code** is licensed under the MIT License (`LICENSE`, Copyright cloudbydefault, 2026). That license applies to the software only.

The materials below are **datasets and assets** bundled or built into the application. Their licenses are **independent** of the MIT license and are **not** relicensed by Versefolio.

This file is an engineering inventory, not legal advice.

## Scripture translations (display text in `scripture.sqlite`)

| Work | Edition ID | License | Attribution |
|------|------------|---------|---------------|
| Berean Standard Bible | `BSB` | Public domain (publisher terms) | Berean Bible — https://berean.bible/terms.htm |
| Louis Segond 1910 | `LSG1910` | Public domain (text) | eBible / Segond 1910 — https://ebible.org/Scriptures/details.php?id=fraLSG |

**Not bundled:** French word-level Strong’s overlays derived from LSG USFM — redistribution **unverified** (`docs/LSG_STRONGS_ANNOTATIONS.md`).

## Original languages and lexicon (STEPBible)

| Data | License | Source |
|------|---------|--------|
| TAHOT, TAGNT, TBESH, TBESG, TEHMC, TEGMC, TVTMS | CC BY 4.0 | https://github.com/STEPBible/STEPBible-Data (pin: `data/sources/stepbible/ACQUISITION.json`) |
| TIPNR (proper names) | CC BY 4.0 | STEPBible-Data / Tyndale House Cambridge |

## Greek New Testament display witness

| Data | License | Source |
|------|---------|--------|
| SBL Greek New Testament | CC BY 4.0 | https://sblgnt.com/license/ — pin: `data/sources/sblgnt/ACQUISITION.json` |

## Reference library (`reference.sqlite`)

| Dataset | License | Source |
|---------|---------|--------|
| OpenBible cross-references | CC BY 4.0 | https://www.openbible.info/labs/cross-references/ |
| OpenBible Bible geocoding | CC BY 4.0 | https://github.com/openbibleinfo/Bible-Geocoding-Data |
| Theographic Bible Metadata | **CC BY-SA 4.0** | https://github.com/robertrouse/theographic-bible-metadata |
| STEPBible TIPNR | CC BY 4.0 | STEPBible.org |

ShareAlike may apply to adapted Theographic-derived database contents — preserve attribution and license notice.

## Offline Biblical Atlas (`public/map/atlas/`)

| Data | License | Source |
|------|---------|--------|
| Natural Earth 1:110m physical vectors (world) | Public domain | https://www.naturalearthdata.com/ — `public/map/ATTRIBUTION.md` |
| Natural Earth 1:10m physical vectors (clipped) | Public domain | nvkelso/natural-earth-vector `v5.1.2`; `npm run build:map` |
| Optional 1:50m shaded relief crop | Public domain | Natural Earth `NE1_50M_SR_W_CB` when acquired |
| Biblical region reference labels | MIT (curation) | Point labels only — not boundaries |

## Fonts (npm, bundled in frontend build)

| Package | License |
|---------|---------|
| `@fontsource/inter` | SIL Open Font License 1.1 |
| `@fontsource/source-serif-4` | SIL OFL 1.1 |
| `@fontsource/noto-serif`, `@fontsource/noto-serif-hebrew` | SIL OFL 1.1 |

## Runtime dependencies

Rust crates and npm packages are licensed per their respective `Cargo.lock` / `package-lock.json` entries (mostly MIT/Apache-2.0). No separate NOTICE is generated automatically; use `cargo license` / `license-checker` before 1.0 if required by your chosen app license.

### Biblical Atlas (frontend)

| Package | Version (pinned) | License |
|---------|------------------|---------|
| `leaflet` | 1.9.4 | BSD-2-Clause |
| `leaflet.markercluster` | 1.5.3 | MIT |

Map attribution in the UI: Natural Earth physical vectors (offline). See `public/map/ATTRIBUTION.md`.

## Attribution in the product

About → references `docs/SOURCES.md` and this file. **Packaged `.app` should include a copy of this file before public download** (see `docs/PUBLICATION_BLOCKERS.md`).