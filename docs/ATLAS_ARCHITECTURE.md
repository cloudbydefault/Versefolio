# Biblical Atlas — rendering architecture (0.4.0-beta.1)

## Decision

Ship a **static regional atlas** for public beta: pre-rendered PNG maps generated from existing Natural Earth GeoJSON, with **HTML marker overlays** and **HTML geographic labels** (hydrography and regions) positioned by equirectangular percent coordinates. Basemap PNGs omit embedded place names so zoom does not magnify map typography. **Viewport zoom** (100–1000%, stepped) and scroll/drag pan enlarge a shared image+overlay canvas inside a bounded scroll area; markers and labels stay fixed screen size. No Leaflet, WebGL, runtime vector engine, or terrain toggle.

## Stack

| Layer | Technology |
|-------|------------|
| Map images | PNG, built by `scripts/render-static-atlas-maps.py` (Pillow + NE GeoJSON) |
| Metadata | `public/map/atlas/static/manifest.json` (bounds, width, height, image URL per view) |
| Marker placement | `latLonToPercent()` — WGS84 to % left/top on the image |
| Regional tabs | Six **overview** views plus four **study** maps (Jerusalem & Judea, Sea of Galilee, central Samaria, Jordan Valley & Dead Sea) at NE 10m bounds |
| Places | `reference.sqlite` via existing Tauri APIs |
| Resilience | `AtlasErrorBoundary` + `AtlasPlaceListFallback` (searchable place list) |
| Workspace | Left: searchable, filterable place list with multi-select. Right: map shows **selected** places by default |
| Map navigation | Selection picks the smallest fitting regional map, contextual zoom, and fit-to-bounds; manual pan/zoom until selection or **Fit selection** / **Reset** |
| Reference overlay | Optional **Major** or **All** context markers (off by default) |
| Disambiguation | Subtitles in the list (type, source, description); OpenBible “Babylon *n*” near Rome labeled separately from Mesopotamian Babylon |
| Themes | Map colors are fixed at build time (conventional atlas palette); chrome uses app CSS tokens |

## Build

```bash
npm run build:map   # clips vectors + renders static PNGs into public/map/atlas/static/
npm run verify:map  # manifest + ten PNGs (six overview, four study)
```

## Runtime files

- `src/components/explorer/atlas/BiblicalAtlas.tsx`
- `src/lib/atlas/static/*`

## Incident log

Leaflet regression (blank window): `docs/ATLAS_RUNTIME_INCIDENT.md`.