# Atlas rendering validation (0.4.0-beta.1)

## Native GUI (primary)

After `CARGO_TARGET_DIR=src-tauri/target npm run package:app:bundle`:

```bash
npm run demo
```

`scripts/demo.sh` resolves `src-tauri/target/release/bundle/macos/Versefolio.app` and warns if `dist/` is newer than the bundled binary (stale package).

**Manual checks** (Bible Explorer → Maps): land/sea contrast, 10–15px labels, clustering at world zoom, regional presets, no Terrain toggle when `terrain_built: false`.

## Automated

- `src/lib/atlas/atlasGeography.test.ts` — Cairo/Jerusalem on land; sea samples in ocean layer.
- `src/lib/atlas/atlasViewTransform.test.ts` — preset framing math.
- `npm run verify:map` — `public/map/MANIFEST.json` checksums.

Playwright screenshots (`npm run render:atlas`) are optional; they do not gate release.

## Renderer notes (this correction)

- Geographic labels: HTML overlay with **CSS px** (Tauri WebView-safe), not SVG user units inside scaled groups.
- Presets: `viewTransformForBounds` on the same `d3-geo` projection as vectors/markers.
- Theme tokens: stronger `--atlas-land` vs `--atlas-ocean` (light and dark).
- Terrain UI: only when `MANIFEST.json` `terrain_built: true`.