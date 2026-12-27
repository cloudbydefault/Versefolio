# Atlas rendering validation (0.4.0-beta.1)

## Native GUI (primary)

```bash
npm run package:app:bundle
npm run demo
```

**Manual checks** (Bible Explorer → Maps):

1. Switching regional tabs updates the map image; Maps does **not** blank the rest of the app.
2. Markers appear on land; search (e.g. Dothan) selects a place and switches to the best regional view.
3. Place panel: Scripture references, uncertain notes, Add to Space.
4. If map assets fail, the **place list fallback** appears with the same search and panel behavior.

## Automated

- `src/lib/atlas/static/staticAtlas.test.ts` — six views, bounds, Jerusalem/Babylon view pick.
- `src/lib/atlas/atlasGeography.test.ts` — source GeoJSON land/ocean checks.
- `npm run verify:map` — static PNGs + manifest required.

Playwright (`npm run render:atlas`) is optional.