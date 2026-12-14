export type AtlasPreset = {
  id: string;
  label: string;
  lon: { min: number; max: number };
  lat: { min: number; max: number };
};

/** Viewport shortcuts — modern geographic extents, not historical borders. */
export const ATLAS_PRESETS: AtlasPreset[] = [
  {
    id: "world",
    label: "Biblical world",
    lon: { min: -14, max: 68 },
    lat: { min: 8, max: 48 },
  },
  {
    id: "israel",
    label: "Israel & Judah",
    lon: { min: 34, max: 36.8 },
    lat: { min: 29.5, max: 33.5 },
  },
  {
    id: "galilee",
    label: "Galilee & Samaria",
    lon: { min: 34.8, max: 36.2 },
    lat: { min: 31.8, max: 33.4 },
  },
  {
    id: "egypt",
    label: "Egypt & Sinai",
    lon: { min: 24, max: 36 },
    lat: { min: 22, max: 32 },
  },
  {
    id: "mesopotamia",
    label: "Mesopotamia",
    lon: { min: 40, max: 52 },
    lat: { min: 30, max: 38 },
  },
  {
    id: "anatolia",
    label: "Asia Minor & Greece",
    lon: { min: 20, max: 32 },
    lat: { min: 34, max: 42 },
  },
  {
    id: "mediterranean",
    label: "Eastern Mediterranean",
    lon: { min: 12, max: 36 },
    lat: { min: 30, max: 42 },
  },
];

export const ATLAS_CLIP_BBOX = ATLAS_PRESETS[0]!;