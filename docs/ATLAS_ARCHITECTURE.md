# Biblical Atlas — rendering architecture (0.4.0-beta.1)

## Decision

**Leaflet 1.9.4** (`BiblicalAtlas.tsx`) is the authoritative map engine for center, zoom, and bounds. The previous custom SVG + `d3-geo` camera was removed; Natural Earth GeoJSON and place APIs are unchanged.

| Criterion | Leaflet (chosen) | Custom SVG + d3-geo (retired) |
|-----------|------------------|-------------------------------|
| Pan / zoom after drag | Native map behavior | Fragile manual transform |
| Offline | GeoJSON + CSS + bundled JS only | Same vectors, custom bugs |
| Clustering | `leaflet.markercluster` | Ad-hoc grid clustering |
| Attribution / scale | Built-in controls | Hand-rolled |

## Stack

| Layer | Technology |
|-------|------------|
| Map engine | Leaflet 1.9.4, `leaflet.markercluster` 1.5.3 |
| Basemap vectors | Natural Earth 1:110m (world) + 1:10m clipped (`mapshaper -clip -rewind`), `public/map/atlas/` |
| Ocean / land / hydro | GeoJSON path layers; paints from CSS tokens (`--atlas-*` via `readAtlasPaint`) |
| Resolution swap | World group below zoom 5; region detail at zoom ≥ 5 (`REGION_DETAIL_MIN_ZOOM`) |
| Terrain | Optional WebP + meta JSON; UI hidden when `MANIFEST.json` `terrain_built` is false |
| Places | `reference.sqlite` coordinates (OpenBible + Theographic/TIPNR) |
| Place markers | `L.circleMarker` in `L.markerClusterGroup` |
| Geographic labels | Point GeoJSON + screen-space collision (`layoutScreenLabels`) as `L.divIcon` markers |
| Themes | `data-theme` mutation → `restyleLayers()` |
| Validation | Vitest (`presetBounds`, geography helpers); optional Playwright snapshot harness |

## Files

- `src/components/explorer/atlas/BiblicalAtlas.tsx` — UI shell + Leaflet map
- `src/lib/atlas/leaflet/` — layer URLs, preset bounds, paint tokens
- `src/lib/atlas/atlasScreenLabels.ts`, `labels.ts` — label collision (shared)

## Non-goals (this release)

- Ancient political boundaries or reconstructed routes.
- Runtime network map fetches or external tile servers.

## Reproducibility

`scripts/acquire-map-sources.sh`, `scripts/build-map-assets.py`, `public/map/MANIFEST.json`.