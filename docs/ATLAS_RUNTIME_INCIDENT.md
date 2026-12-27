# Biblical Atlas — Leaflet blank-window incident (7180a44)

## Symptom

Choosing **Bible Explorer → Maps** left the **entire** Versefolio window blank, not only the map panel.

## Cause

`BiblicalAtlas` mounted **Leaflet** and **leaflet.markercluster** inside the Explorer subtree. Any **uncaught exception** during that mount (map container lifecycle, cluster plugin integration, or layer setup) propagated to the root React tree. Versefolio had **no error boundary** around the Explorer Maps view, so React unmounted the full application UI.

There was no separate shell crash — the WebView remained running with an empty React root.

## Fix (0.4.0-beta.1 static atlas)

1. **Removed** Leaflet, MarkerCluster, runtime GeoJSON vector rendering, pan/zoom, and clustering from the shipped UI.
2. **Added** `AtlasErrorBoundary` and `AtlasPlaceListFallback` so atlas failures show a place list instead of blanking the app.
3. **Replaced** the interactive engine with **pre-rendered PNG regional maps** plus percentage-positioned HTML markers (`docs/ATLAS_ARCHITECTURE.md`).

## Prevention

- Keep Maps behind a localized error boundary.
- Prefer build-time cartography for beta stability; avoid heavy map runtimes in the main Explorer bundle unless isolated and boundary-wrapped.