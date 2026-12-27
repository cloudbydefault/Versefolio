# Offline Biblical Atlas (0.4.0-beta.1)

Versefolio ships a **Biblical Atlas** in Bible Explorer → **Maps** and dedicated map research tabs.

## Architecture

See `docs/ATLAS_ARCHITECTURE.md`. Summary: **Leaflet** (offline, bundled) with dual-resolution Natural Earth GeoJSON vectors, marker clustering, screen-space geographic labels, no online tiles.

## Basemap data

| Asset | Source | Role |
|-------|--------|------|
| `public/map/atlas/world/ne_110m_*.geojson` | Natural Earth 1:110m physical | World overview |
| `public/map/atlas/region/ne10m_*.geojson` | Natural Earth 1:10m physical (clipped) | Regional detail |
| `public/map/atlas/hydro-labels.geojson` | Derived from NE linework + documented sea label points | Water feature names |
| `public/map/atlas/biblical-regions.geojson` | Curated reference **points** | Region names (not borders) |
| `public/map/atlas/terrain-biblical.webp` | Optional NE shaded relief crop | Only when `terrain_built: true` in manifest (toggle hidden otherwise) |

Clip extent (WGS84): `[-14, 8, 68, 48]` — working biblical-world window, not a territorial claim.

Checksums and versions: `public/map/MANIFEST.json`.

## Reproducible build

```bash
npm run acquire:map   # stage Natural Earth 10m GeoJSON under data/sources/map/ (gitignored)
npm run build:map     # mapshaper -clip -rewind, emit public/map/atlas/
npm run verify:map    # manifest + required files (runs before packaging)
```

Packaging does **not** download map data.

## Places layer

Coordinates from bundled `reference.sqlite` (OpenBible geocoding + Theographic). Labels use scripture association counts and a documented major-place priority list (`atlas_places.rs`). **Unlocated** places have no marker.

## Interaction

Regional presets, zoom in/out, reset (Biblical world), fit results, search (names + aliases), clustering, layer toggles, scale bar, fullscreen, integrated place panel, study-passage highlighting when a verse is selected in Scripture.

## Limitations

- **Modern** physical geography only — not ancient coastlines, kingdoms, or routes.
- No inferred journey polylines.
- Shaded relief requires a successful `acquire:map` relief ZIP; if Natural Earth’s raster URL is unavailable, vector layers still ship (`terrain_built: false` in manifest).
- OpenBible stores one primary coordinate per place; alternative identifications are not all drawn unless present as separate records.
- Mediterranean / Red Sea / Persian Gulf labels use documented cartographic positions when not extracted from linework centroids.

## Footprint

Target additional atlas payload &lt; 50 MiB. Current clipped bundle is ~3.5 MiB (see `verify:map` output).

## Screenshots

Use `npm run demo` (isolated workspace, no personal paths). Capture Maps at **Biblical world** and **Israel & Judah** presets with labels and legend visible.