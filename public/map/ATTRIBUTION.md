# Map data attribution

## Natural Earth

Physical vector and raster data © Natural Earth (public domain).

- Terms: https://www.naturalearthdata.com/about/terms-of-use/
- Atlas vectors: 1:110m world layers + 1:10m layers clipped to the biblical-world build extent (see `public/map/MANIFEST.json`).
- Build: `npm run acquire:map` && `npm run build:map`

## Versefolio cartographic labels

Supplemental sea label positions and biblical **region name** points in `biblical-regions.geojson` are curated for orientation only. They do not represent ancient or modern administrative boundaries.

## Place markers

Biblical place coordinates come from bundled `reference.sqlite` (OpenBible geocoding, CC BY 4.0; Theographic, CC BY 4.0). Modern physical basemap does not imply historical site identification certainty.