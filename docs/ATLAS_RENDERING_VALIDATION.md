# Atlas rendering validation (0.4.0-beta.1)

## Native GUI (primary)

After `npm run package:app:bundle` from the repo root (canonical output: `src-tauri/target/release/bundle/macos/Versefolio.app`):

```bash
npm run demo
```

`scripts/demo.sh` resolves the newest `Versefolio.app` under `src-tauri/target` and warns if `dist/` is newer than the bundled binary (stale package).

**Manual acceptance** (Bible Explorer → Maps):

1. Mediterranean Sea and surrounding land are clearly distinguishable.
2. Every regional preset shows intended geography (including Mesopotamia — not a blank ocean field).
3. Pan to Jerusalem (or Babylon / Galilee), zoom in three times, zoom out twice — view stays on the same area.
4. Search Dothan, select marker, open Scripture references in the place panel.
5. Toggle map layers — viewport must not reset.
6. Light and dark themes; confirm offline (no network requests for basemap).

Cluster clicks should zoom or spiderfy to reveal contained places.

## Automated

- `src/lib/atlas/atlasGeography.test.ts` — Cairo/Jerusalem on land; sea samples in ocean layer.
- `src/lib/atlas/leaflet/presetBounds.test.ts` — regional preset bounds.
- `npm run verify:map` — `public/map/MANIFEST.json` checksums.

Playwright screenshots (`npm run render:atlas`) are optional; they do not gate release.

## Renderer notes

- **Leaflet** owns center, zoom, and bounds; no parallel custom camera.
- Basemap: Natural Earth GeoJSON path layers; theme via `--atlas-*` CSS variables.
- Geographic labels: collision in screen space (`layoutScreenLabels`) + `L.divIcon` markers.
- Presets: `map.fitBounds(presetBoundsById(...))`.
- Terrain UI: only when `MANIFEST.json` `terrain_built: true` (currently false).