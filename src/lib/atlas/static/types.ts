export type StaticAtlasBounds = {
  west: number;
  east: number;
  south: number;
  north: number;
};

export type StaticAtlasTier = "overview" | "study";

export type StaticAtlasView = {
  id: string;
  label: string;
  image: string;
  width: number;
  height: number;
  bounds: StaticAtlasBounds;
  projection: "equirectangular";
  tier?: StaticAtlasTier;
};

export type StaticAtlasManifest = {
  version: string;
  views: StaticAtlasView[];
  attribution: string;
};

export type PlaceVisMode = "major" | "all" | "study";

/** Optional reference markers on the map (selection is always shown). */
export type PlaceOverlayMode = "none" | "major" | "all";