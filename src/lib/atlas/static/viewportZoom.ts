export const ATLAS_ZOOM_LEVELS = [100, 150, 200, 300] as const;
export type AtlasZoomLevel = (typeof ATLAS_ZOOM_LEVELS)[number];

export function nextZoomLevel(current: AtlasZoomLevel, direction: 1 | -1): AtlasZoomLevel {
  const i = ATLAS_ZOOM_LEVELS.indexOf(current);
  const j = Math.max(0, Math.min(ATLAS_ZOOM_LEVELS.length - 1, i + direction));
  return ATLAS_ZOOM_LEVELS[j]!;
}

export function canvasSize(
  baseWidth: number,
  baseHeight: number,
  zoomPercent: AtlasZoomLevel,
): { width: number; height: number } {
  const s = zoomPercent / 100;
  return { width: baseWidth * s, height: baseHeight * s };
}

/** Preserve the geographic point at the viewport center after zoom changes. */
export function scrollForZoomAroundCenter(
  viewportWidth: number,
  viewportHeight: number,
  scrollLeft: number,
  scrollTop: number,
  baseWidth: number,
  baseHeight: number,
  oldZoom: AtlasZoomLevel,
  newZoom: AtlasZoomLevel,
): { scrollLeft: number; scrollTop: number } {
  const old = canvasSize(baseWidth, baseHeight, oldZoom);
  const next = canvasSize(baseWidth, baseHeight, newZoom);
  const cx = scrollLeft + viewportWidth / 2;
  const cy = scrollTop + viewportHeight / 2;
  const fx = old.width > 0 ? cx / old.width : 0.5;
  const fy = old.height > 0 ? cy / old.height : 0.5;
  let sl = fx * next.width - viewportWidth / 2;
  let st = fy * next.height - viewportHeight / 2;
  const maxSl = Math.max(0, next.width - viewportWidth);
  const maxSt = Math.max(0, next.height - viewportHeight);
  sl = Math.max(0, Math.min(maxSl, sl));
  st = Math.max(0, Math.min(maxSt, st));
  return { scrollLeft: sl, scrollTop: st };
}