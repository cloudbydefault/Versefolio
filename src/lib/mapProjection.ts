/** Map layer coordinates (920×460 equirectangular) → screen pixels after pan/zoom. */
export function mapLayerToScreen(
  layerX: number,
  layerY: number,
  tx: number,
  ty: number,
  scale: number,
): { sx: number; sy: number } {
  return { sx: tx + layerX * scale, sy: ty + layerY * scale };
}

export const MAP_MARKER_RADIUS = { normal: 4, focus: 7, stroke: 2 } as const;
export const MAP_LABEL_PX = 12;