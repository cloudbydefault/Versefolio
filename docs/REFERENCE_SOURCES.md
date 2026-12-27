# Reference source acquisition

Pinned manifest: `data/sources/reference/SOURCE_MANIFEST.json` (immutable **commit SHAs**, not branch names alone).

| Dataset | Acquire |
|---------|---------|
| OpenBible cross-references | `cross-references.zip` → `cross_references.txt` (record SHA-256 in manifest) |
| STEPBible TIPNR | `tipnr.txt` @ commit `5de0a47f…` (see STEPBible `ACQUISITION.json`) |
| Bible Geocoding | GitHub archive @ `7eb18a5e…` → `Bible-Geocoding-Data-main/data/ancient.jsonl` |
| Theographic | GitHub archive @ `4886c5ad…` → `theographic-bible-metadata-master/CSV/` |

Helper script (network): `scripts/acquire-reference.sh`

Run `npm run build:reference` after sources are present. `npm run package:app` runs `verify:reference` only — it does not rebuild.

**Reference fingerprint (bundled DB):** `0.4.0-beta.1-atlas-timeline-1` (schema v3 event chronology fields). Event/people years: Theographic ISO astronomical (Jones); verse `yearNum` is separate — `docs/CHRONOLOGY_AUDIT.md`.

## Offline atlas (Natural Earth)

| Dataset | Acquire |
|---------|---------|
| Natural Earth 1:10m physical vectors | `npm run acquire:map` → `data/sources/map/natural-earth-10m/` (tag `v5.1.2` on nvkelso/natural-earth-vector) |
| Optional 1:50m shaded relief | Same script (ZIP from naturalearthdata.com when available) |

Build clipped atlas assets: `npm run build:map` → `public/map/atlas/` + `public/map/MANIFEST.json`. Verified by `npm run verify:map` before packaging.