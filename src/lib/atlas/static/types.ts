export type StaticAtlasBounds = {
  west: number;
  east: number;
  south: number;
  north: number;
};

export type StaticAtlasView = {
  id: string;
  label: string;
  image: string;
  width: number;
  height: number;
  bounds: StaticAtlasBounds;
  projection: "equirectangular";
};

export type StaticAtlasManifest = {
  version: string;
  views: StaticAtlasView[];
  attribution: string;
};