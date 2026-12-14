# Data licensing and redistribution

## Principles

1. **Corpus text** (BSB, LSG1910) is public-domain **translation text** in the shipped database; verify publisher terms before mirroring USFM elsewhere.
2. **STEPBible** annotations (Strong’s, morphology, Hebrew/Greek witnesses) are **CC BY 4.0** — attribution required; does not grant NA28 or proprietary text rights.
3. **SBLGNT** Greek display text is **CC BY 4.0** per https://sblgnt.com/license/
4. **OpenBible** cross-references and geocoding are **CC BY 4.0**
5. **Theographic** is **CC BY-SA 4.0** — ShareAlike may apply to adapted exports of reference data
6. **Natural Earth** physical vectors: public domain with attribution appreciated
7. **LSG Strong’s JSONL** (`data/generated/lsg_strong_markup.jsonl`) is **local-only** — not redistributed; rights unverified

## Pinned acquisition

| Component | Record |
|-----------|--------|
| STEPBible corpus files | `data/sources/stepbible/ACQUISITION.json` (`upstream_commit`) |
| SBLGNT | `data/sources/sblgnt/ACQUISITION.json` (`upstream_ref: v1.2`) |
| Reference datasets | `data/sources/reference/SOURCE_MANIFEST.json` |
| Atlas vectors | `public/map/MANIFEST.json` (built from Natural Earth `v5.1.2`) |
| USFM trees | Manual download; record SHA-256 in corpus `import_manifest` at build time |

Branch names alone (`master`, `main`) are **insufficient** for reproducibility — archive a commit SHA or release asset and record checksums in the manifest when acquiring.

## What public clones are expected to build locally

- `scripture.sqlite` — from USFM + STEPBible + SBLGNT (see `docs/SOURCES.md`, `docs/REPRODUCIBLE_BUILDS.md`)
- `reference.sqlite` — from downloaded reference sources (`npm run build:reference`)

Neither database is committed to Git.

## User data

`workspace.sqlite` (notes, Spaces, highlights) stays in the application data directory, is gitignored, and is **never** bundled in release artifacts.