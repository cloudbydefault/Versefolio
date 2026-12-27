export type AtlasPaint = {
  ocean: string;
  land: string;
  water: string;
  coast: string;
};

export function readAtlasPaint(): AtlasPaint {
  const s = getComputedStyle(document.documentElement);
  const pick = (name: string, fallback: string) => s.getPropertyValue(name).trim() || fallback;
  return {
    ocean: pick("--atlas-ocean", "#0f1e2e"),
    land: pick("--atlas-land", "#3d5240"),
    water: pick("--atlas-water", "#2f5f7a"),
    coast: pick("--atlas-coast-stroke", "rgba(255,255,255,0.18)"),
  };
}