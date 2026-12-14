# Offline maps (0.4.0-beta.1)

Versefolio ships an **offline** Bible Explorer map:

- **Basemap:** Natural Earth **1:110m physical** vectors (land, ocean, major rivers, lakes) in `public/map/*.geojson` (~330 KB total). Attribution in `public/map/ATTRIBUTION.md`.
- **Projection:** Equirectangular (`d3-geo`), shared by basemap layers and biblical place markers.
- **Markers:** Coordinates from `reference.sqlite` (Theographic + OpenBible geocoding), overlaid on modern geography.
- **Interaction:** Pan, wheel zoom, reset, fit filtered results, place search, marker select → place profile tab, labels when zoomed or focused, dashed markers when `confidence < 0.5`.
- **Themes:** Land/water colors use CSS variables; readable in light and dark UI themes.

## Limitations

- Basemap depicts **present-day** physical geography, not ancient coastlines, routes, or political borders.
- No network tiles, Mapbox, Google Maps, or other online APIs.
- Straight-line placement only; no inferred travel routes.
- TIPNR place coordinates are not imported when absent from geocoding sources; map uses rows with lat/lon in `biblical_places`.