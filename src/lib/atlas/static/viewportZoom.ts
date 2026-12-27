export const ATLAS_ZOOM_LEVELS = [100, 150, 200, 300, 400, 600, 800, 1000] as const;
export type AtlasZoomLevel = (typeof ATLAS_ZOOM_LEVELS)[number];

export type ViewportDimensions = { width: number; height: number };

/** Ignore zero-size ResizeObserver readings; keep the last positive measurement. */
export function resolveViewportDimensions(
  measured: ViewportDimensions,
  lastValid: ViewportDimensions,
): ViewportDimensions {
  if (measured.width > 0 && measured.height > 0) return measured;
  return lastValid;
}

export function nextZoomLevel(current: AtlasZoomLevel, direction: 1 | -1): AtlasZoomLevel {
  const i = ATLAS_ZOOM_LEVELS.indexOf(current);
  const j = Math.max(0, Math.min(ATLAS_ZOOM_LEVELS.length - 1, i + direction));
  return ATLAS_ZOOM_LEVELS[j]!;
}

/** Scale the raster to fit inside the viewport at 100% while preserving aspect ratio. */
export function fitScale(
  imageWidth: number,
  imageHeight: number,
  viewportWidth: number,
  viewportHeight: number,
): number {
  if (viewportWidth <= 0 || viewportHeight <= 0 || imageWidth <= 0 || imageHeight <= 0) return 0;
  return Math.min(viewportWidth / imageWidth, viewportHeight / imageHeight);
}

export function displayCanvasSize(
  imageWidth: number,
  imageHeight: number,
  fit: number,
  zoomPercent: AtlasZoomLevel,
): { width: number; height: number } {
  const z = zoomPercent / 100;
  return { width: imageWidth * fit * z, height: imageHeight * fit * z };
}

export function scrollPadDimensions(
  canvasWidth: number,
  canvasHeight: number,
  viewportWidth: number,
  viewportHeight: number,
): { padWidth: number; padHeight: number; offsetX: number; offsetY: number } {
  const padWidth = Math.max(viewportWidth, canvasWidth);
  const padHeight = Math.max(viewportHeight, canvasHeight);
  return {
    padWidth,
    padHeight,
    offsetX: (padWidth - canvasWidth) / 2,
    offsetY: (padHeight - canvasHeight) / 2,
  };
}

function clampScroll(
  sl: number,
  st: number,
  padWidth: number,
  padHeight: number,
  viewportWidth: number,
  viewportHeight: number,
): { scrollLeft: number; scrollTop: number } {
  const maxSl = Math.max(0, padWidth - viewportWidth);
  const maxSt = Math.max(0, padHeight - viewportHeight);
  return {
    scrollLeft: Math.max(0, Math.min(maxSl, sl)),
    scrollTop: Math.max(0, Math.min(maxSt, st)),
  };
}

/** Centered fit overview: padded scroll surface with map centered at scroll origin. */
export function overviewScroll(): { scrollLeft: number; scrollTop: number } {
  return { scrollLeft: 0, scrollTop: 0 };
}

/** Preserve the map point under the viewport center when zoom changes. */
export function scrollForZoomAroundCenter(
  viewportWidth: number,
  viewportHeight: number,
  scrollLeft: number,
  scrollTop: number,
  imageWidth: number,
  imageHeight: number,
  fit: number,
  oldZoom: AtlasZoomLevel,
  newZoom: AtlasZoomLevel,
): { scrollLeft: number; scrollTop: number } {
  const oldCanvas = displayCanvasSize(imageWidth, imageHeight, fit, oldZoom);
  const newCanvas = displayCanvasSize(imageWidth, imageHeight, fit, newZoom);
  const oldPad = scrollPadDimensions(oldCanvas.width, oldCanvas.height, viewportWidth, viewportHeight);
  const newPad = scrollPadDimensions(newCanvas.width, newCanvas.height, viewportWidth, viewportHeight);

  const cx = scrollLeft + viewportWidth / 2;
  const cy = scrollTop + viewportHeight / 2;
  const mx = cx - oldPad.offsetX;
  const my = cy - oldPad.offsetY;
  const fx = oldCanvas.width > 0 ? mx / oldCanvas.width : 0.5;
  const fy = oldCanvas.height > 0 ? my / oldCanvas.height : 0.5;

  const newCx = newPad.offsetX + fx * newCanvas.width;
  const newCy = newPad.offsetY + fy * newCanvas.height;

  return clampScroll(
    newCx - viewportWidth / 2,
    newCy - viewportHeight / 2,
    newPad.padWidth,
    newPad.padHeight,
    viewportWidth,
    viewportHeight,
  );
}

export function scrollToMarkerOnMap(
  viewportWidth: number,
  viewportHeight: number,
  imageWidth: number,
  imageHeight: number,
  fit: number,
  zoomPercent: AtlasZoomLevel,
  leftPct: number,
  topPct: number,
): { scrollLeft: number; scrollTop: number } {
  const canvas = displayCanvasSize(imageWidth, imageHeight, fit, zoomPercent);
  const pad = scrollPadDimensions(canvas.width, canvas.height, viewportWidth, viewportHeight);
  const px = pad.offsetX + (leftPct / 100) * canvas.width;
  const py = pad.offsetY + (topPct / 100) * canvas.height;
  return clampScroll(
    px - viewportWidth / 2,
    py - viewportHeight / 2,
    pad.padWidth,
    pad.padHeight,
    viewportWidth,
    viewportHeight,
  );
}

/** @deprecated Use displayCanvasSize with fitScale — kept for tests migrating from raw pixel zoom. */
export function canvasSize(
  baseWidth: number,
  baseHeight: number,
  zoomPercent: AtlasZoomLevel,
): { width: number; height: number } {
  const s = zoomPercent / 100;
  return { width: baseWidth * s, height: baseHeight * s };
}