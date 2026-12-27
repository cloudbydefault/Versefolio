# Biblical Atlas — rendering architecture (0.4.0-beta.1)

## Decision

Ship a **static regional atlas** for public beta: pre-rendered PNG maps generated from existing Natural Earth GeoJSON, with **HTML marker overlays** positioned by equirectangular percent coordinates. **Viewport zoom** (100–300%, stepped) and scroll/drag pan enlarge a shared image+marker canvas inside a bounded scroll area; marker dots and labels stay fixed screen size. No Leaflet, WebGL, runtime vector engine, or terrain toggle.

## Stack

| Layer | Technology |
|-------|------------|
| Map images | PNG, built by `scripts/render-static-atlas-maps.py` (Pillow + NE GeoJSON) |
| Metadata | `public/map/atlas/static/manifest.json` (bounds, width, height, image URL per view) |
| Marker placement | `latLonToPercent()` — WGS84 to % left/top on the image |
| Regional tabs | Six views: Biblical World, Israel & Judah, Galilee & Samaria, Egypt & Sinai, Mesopotamia, Asia Minor & Greece |
| Places | `reference.sqlite` via existing Tauri APIs |
| Resilience | `AtlasErrorBoundary` + `AtlasPlaceListFallback` (searchable place list) |
| Labels on map | Major places via `label_priority`; all names when searching or selected |
| Themes | Map colors are fixed at build time (conventional atlas palette); chrome uses app CSS tokens |

## Build

```bash
npm run build:map   # clips vectors + renders static PNGs into public/map/atlas/static/
npm run verify:map  # requires manifest + six PNGs
```

## Runtime files

- `src/components/explorer/atlas/BiblicalAtlas.tsx`
- `src/lib/atlas/static/*`

## Incident log

Leaflet regression (blank window): `docs/ATLAS_RUNTIME_INCIDENT.md`.