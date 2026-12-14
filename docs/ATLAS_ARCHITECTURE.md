# Biblical Atlas — rendering architecture (0.4.0-beta.1)

## Decision

**Retain the existing SVG + `d3-geo` equirectangular renderer** and extend it for atlas cartography. We evaluated introducing MapLibre/Leaflet but rejected a new engine because:

- All assets must ship offline in the app bundle (no style URLs or tile servers).
- Screen-space markers, labels, and clustering are already solved in SVG.
- Vector performance is acceptable for clipped Natural Earth 1:10m layers at regional scale plus a 1:110m world overview.

## Stack

| Layer | Technology |
|-------|------------|
| Basemap vectors | Natural Earth 1:110m (world) + 1:10m (clipped biblical-world extent), GeoJSON in `public/map/atlas/` |
| Terrain relief | Cropped Natural Earth shaded relief WebP/JPEG, georeferenced `<image>` in SVG |
| Places | `reference.sqlite` coordinates (OpenBible geocoding + Theographic), no invented points |
| Projection | `geoEquirectangular`, shared by vectors, raster bounds, and markers |
| Interaction | Pan/zoom transforms on basemap; markers/labels in screen space |
| Clustering | Grid-based screen-space clusters (`src/lib/atlas/cluster.ts`) |
| Themes | CSS variables (`--atlas-*`) aligned with Versefolio charcoal / gold UI |

## Non-goals (this release)

- Ancient political boundaries or reconstructed kingdom polygons.
- Inferred journey polylines or travel routes.
- Runtime download of map data (build-time `npm run build:map` only).

## Reproducibility

See `scripts/acquire-map-sources.sh`, `scripts/build-map-assets.py`, and `public/map/MANIFEST.json` (checksums, source commit, clip bbox).