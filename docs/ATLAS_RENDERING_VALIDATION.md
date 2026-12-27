# Atlas rendering validation (0.4.0-beta.1)

## Native GUI (primary)

```bash
npm run package:app:bundle
npm run demo
```

**Manual checks** (Bible Explorer → Maps):

1. Switching regional tabs updates the map image and **resets** zoom/pan; Maps does **not** blank the rest of the app.
2. Pan to an area, zoom in twice — the same geography stays centered; markers and labels do **not** scale up.
3. Zoom controls: 100 / 150 / 200 / 300% and **Reset view**; drag and trackpad scroll pan the map inside the viewport.
4. Markers appear on land; search (e.g. Dothan) selects a place and switches to the best regional view.
5. Co-located markers offer a small pick list (count badge on stack).
6. Place panel: Scripture references, uncertain notes, Add to Space.
7. If map assets fail, the **place list fallback** appears with the same search and panel behavior.

## Automated

- `src/lib/atlas/static/viewportZoom.test.ts` — zoom steps and center-preserving scroll math.
- `src/lib/atlas/static/staticAtlas.test.ts` — six views, bounds, Jerusalem/Babylon view pick.
- `src/lib/atlas/atlasGeography.test.ts` — source GeoJSON land/ocean checks.
- `npm run verify:map` — static PNGs + manifest required.

Playwright (`npm run render:atlas`) is optional.