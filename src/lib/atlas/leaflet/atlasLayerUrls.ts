/** Offline GeoJSON assets (also copied to dist/map via Vite public/). */
export const ATLAS_LAYER_URLS = {
  world: {
    land: "/map/atlas/world/ne_110m_land.geojson",
    ocean: "/map/atlas/world/ne_110m_ocean.geojson",
    lakes: "/map/atlas/world/ne_110m_rivers_lake_centerlines.geojson",
    rivers: "/map/atlas/world/ne_110m_rivers_lake_centerlines.geojson",
    lakesOnly: "/map/atlas/world/ne_110m_lakes.geojson",
  },
  region: {
    land: "/map/atlas/region/ne10m_land.geojson",
    ocean: "/map/atlas/region/ne10m_ocean.geojson",
    lakes: "/map/atlas/region/ne10m_lakes.geojson",
    rivers: "/map/atlas/region/ne10m_rivers_lake_centerlines.geojson",
    coast: "/map/atlas/region/ne10m_coastline.geojson",
  },
  hydroLabels: "/map/atlas/hydro-labels.geojson",
  biblicalRegions: "/map/atlas/biblical-regions.geojson",
} as const;

export const REGION_DETAIL_MIN_ZOOM = 5;