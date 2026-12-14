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