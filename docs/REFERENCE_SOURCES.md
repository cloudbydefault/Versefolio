# Reference source acquisition

Pinned manifest: `data/sources/reference/SOURCE_MANIFEST.json`

| Dataset | Acquire |
|---------|---------|
| OpenBible cross-references | `curl -L -o cross-references.zip https://a.openbible.info/data/cross-references.zip` → extract `cross_references.txt` |
| STEPBible TIPNR | Raw file from STEPBible-Data `Proper Nouns/` (optional; not fully imported in 0.4.0-beta.1) |
| Bible Geocoding | `bible-geocoding.zip` from openbibleinfo/Bible-Geocoding-Data |
| Theographic | `theographic.zip` from robertrouse/theographic-bible-metadata |

Run `npm run build:reference` after sources are present. Packaging runs `verify:reference` only.