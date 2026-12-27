# Biblical Atlas — rendering architecture (0.4.0-beta.1)

## Decision

**Retain SVG + `d3-geo` equirectangular** (`BiblicalAtlas.tsx`). MapLibre GL JS and Leaflet were considered for cartographic maturity but rejected for this release:

| Criterion | SVG + d3-geo | MapLibre / Leaflet |
|-----------|--------------|---------------------|
| Offline bundle | GeoJSON + CSS only | Local tiles/sprites/fonts/styles (larger, more moving parts) |
| Screen-space labels/clusters | Native SVG pixel coords | Requires symbol layers or HTML markers |
| Licensing | Natural Earth + app MIT | Additional style/tile attribution stacks |
| Reliability fixes this cycle | Ocean backdrop + land-only paint, screen labels | Would not remove need for clipped vectors |

## Stack

| Layer | Technology |
|-------|------------|
| Basemap vectors | Natural Earth 1:110m (world) + 1:10m clipped (`mapshaper -clip -rewind`), `public/map/atlas/` |
| Ocean | Full-viewport SVG rect (`--atlas-ocean`) — **not** ocean polygon fill |
| Land / hydro | Land polygons + rivers/lakes/coastline paths |
| Terrain | Optional WebP + meta JSON; UI gated on `MANIFEST.json` `terrain_built` |
| Places | `reference.sqlite` coordinates (OpenBible + Theographic/TIPNR) |
| Projection | `geoEquirectangular`, shared by vectors, raster bounds, and marker projection |
| Markers / labels | Screen space after pan/zoom; unified collision (`atlasScreenLabels.ts`) |
| Clustering | Grid in pixel space, respects `location_group_key` (`cluster.ts`) |
| Validation | Vitest geography tests + Playwright snapshot harness (`docs/ATLAS_RENDERING_VALIDATION.md`) |

## Non-goals (this release)

- Ancient political boundaries or reconstructed routes.
- Runtime network map fetches.

## Reproducibility

`scripts/acquire-map-sources.sh`, `scripts/build-map-assets.py`, `public/map/MANIFEST.json`.