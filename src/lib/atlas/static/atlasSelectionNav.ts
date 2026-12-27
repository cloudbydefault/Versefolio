import type { ReferencePlaceMapPoint } from "../../../types";
import { boundsArea, pointInBounds } from "./projection";
import type { StaticAtlasBounds, StaticAtlasView } from "./types";
import {
  ATLAS_ZOOM_LEVELS,
  type AtlasZoomLevel,
  displayCanvasSize,
  fitScale,
  scrollToMarkerOnMap,
} from "./viewportZoom";

export type SelectionMapPick = {
  view: StaticAtlasView;
  outside: ReferencePlaceMapPoint[];
};

function selectionBBox(places: Pick<ReferencePlaceMapPoint, "latitude" | "longitude">[], pad = 0.025): StaticAtlasBounds {
  const lats = places.map((p) => p.latitude);
  const lons = places.map((p) => p.longitude);
  return {
    south: Math.min(...lats) - pad,
    north: Math.max(...lats) + pad,
    west: Math.min(...lons) - pad,
    east: Math.max(...lons) + pad,
  };
}

function bboxInsideView(bbox: StaticAtlasBounds, view: StaticAtlasView): boolean {
  return (
    bbox.west >= view.bounds.west &&
    bbox.east <= view.bounds.east &&
    bbox.south >= view.bounds.south &&
    bbox.north <= view.bounds.north
  );
}

function smallestView(views: StaticAtlasView[]): StaticAtlasView {
  return views.reduce((a, b) => (boundsArea(a.bounds) <= boundsArea(b.bounds) ? a : b));
}

/** Smallest map that contains every selected coordinate, else best overview with explicit outside list. */
export function pickViewForSelection(
  places: ReferencePlaceMapPoint[],
  views: StaticAtlasView[],
): SelectionMapPick {
  if (places.length === 0) {
    return { view: views.find((v) => v.id === "world") ?? views[0]!, outside: [] };
  }
  if (places.length === 1) {
    const p = places[0]!;
    const view = pickViewForSinglePlace(p, views);
    const outside = pointInBounds(p.latitude, p.longitude, view.bounds) ? [] : [p];
    return { view, outside };
  }

  const bbox = selectionBBox(places);
  const containing = views.filter((v) => bboxInsideView(bbox, v));
  if (containing.length > 0) {
    const hasStudy = containing.some((v) => v.tier === "study");
    const pool = hasStudy ? containing.filter((v) => v.tier === "study") : containing;
    const view = smallestView(pool.length > 0 ? pool : containing);
    return { view, outside: places.filter((p) => !pointInBounds(p.latitude, p.longitude, view.bounds)) };
  }

  const scored = views.map((view) => ({
    view,
    inside: places.filter((p) => pointInBounds(p.latitude, p.longitude, view.bounds)).length,
  }));
  scored.sort((a, b) => {
    if (b.inside !== a.inside) return b.inside - a.inside;
    return boundsArea(a.view.bounds) - boundsArea(b.view.bounds);
  });
  const view = scored[0]!.view;
  return {
    view,
    outside: places.filter((p) => !pointInBounds(p.latitude, p.longitude, view.bounds)),
  };
}

export function pickViewForSinglePlace(
  place: Pick<ReferencePlaceMapPoint, "latitude" | "longitude">,
  views: StaticAtlasView[],
): StaticAtlasView {
  const containing = views.filter((v) => pointInBounds(place.latitude, place.longitude, v.bounds));
  if (containing.length === 0) {
    return views.find((v) => v.id === "world") ?? views[0]!;
  }
  const hasStudy = containing.some((v) => v.tier === "study");
  const pool = hasStudy ? containing.filter((v) => v.tier === "study") : containing;
  return smallestView(pool.length > 0 ? pool : containing);
}

function bboxPercentsOnView(bbox: StaticAtlasBounds, view: StaticAtlasView) {
  const west = ((bbox.west - view.bounds.west) / (view.bounds.east - view.bounds.west)) * 100;
  const east = ((bbox.east - view.bounds.west) / (view.bounds.east - view.bounds.west)) * 100;
  const top = ((view.bounds.north - bbox.north) / (view.bounds.north - view.bounds.south)) * 100;
  const bottom = ((view.bounds.north - bbox.south) / (view.bounds.north - view.bounds.south)) * 100;
  return {
    leftPct: Math.max(0, Math.min(100, west)),
    rightPct: Math.max(0, Math.min(100, east)),
    topPct: Math.max(0, Math.min(100, top)),
    bottomPct: Math.max(0, Math.min(100, bottom)),
  };
}

function zoomLevelToFitBox(
  imageWidth: number,
  imageHeight: number,
  fit: number,
  viewportWidth: number,
  viewportHeight: number,
  boxWidthPct: number,
  boxHeightPct: number,
  margin = 0.14,
): AtlasZoomLevel {
  const availW = viewportWidth * (1 - margin);
  const availH = viewportHeight * (1 - margin);
  let chosen: AtlasZoomLevel = 100;
  for (const level of ATLAS_ZOOM_LEVELS) {
    const canvas = displayCanvasSize(imageWidth, imageHeight, fit, level);
    const boxW = (boxWidthPct / 100) * canvas.width;
    const boxH = (boxHeightPct / 100) * canvas.height;
    if (boxW <= availW && boxH <= availH) {
      return level;
    }
    chosen = level;
  }
  return chosen;
}

function contextualSingleZoom(view: StaticAtlasView): AtlasZoomLevel {
  if (view.tier === "study") return 300;
  if (view.id === "world") return 400;
  return 200;
}

export type SelectionFit = {
  zoom: AtlasZoomLevel;
  scrollLeft: number;
  scrollTop: number;
};

/** Center and zoom to frame the current selection on the chosen view. */
export function computeSelectionFit(
  places: ReferencePlaceMapPoint[],
  view: StaticAtlasView,
  viewportWidth: number,
  viewportHeight: number,
): SelectionFit {
  const fit = fitScale(view.width, view.height, viewportWidth, viewportHeight);
  if (fit <= 0 || places.length === 0) {
    return { zoom: 100, scrollLeft: 0, scrollTop: 0 };
  }

  const inView = places.filter((p) => pointInBounds(p.latitude, p.longitude, view.bounds));
  const target = inView.length > 0 ? inView : places;

  if (target.length === 1) {
    const p = target[0]!;
    const zoom = contextualSingleZoom(view);
    const leftPct = ((p.longitude - view.bounds.west) / (view.bounds.east - view.bounds.west)) * 100;
    const topPct = ((view.bounds.north - p.latitude) / (view.bounds.north - view.bounds.south)) * 100;
    const scroll = scrollToMarkerOnMap(
      viewportWidth,
      viewportHeight,
      view.width,
      view.height,
      fit,
      zoom,
      leftPct,
      topPct,
    );
    return { zoom, ...scroll };
  }

  const bbox = selectionBBox(target, 0.01);
  const { leftPct, rightPct, topPct, bottomPct } = bboxPercentsOnView(bbox, view);
  const boxWidthPct = Math.max(4, rightPct - leftPct);
  const boxHeightPct = Math.max(4, bottomPct - topPct);
  const zoom = zoomLevelToFitBox(
    view.width,
    view.height,
    fit,
    viewportWidth,
    viewportHeight,
    boxWidthPct,
    boxHeightPct,
  );
  const centerLeft = (leftPct + rightPct) / 2;
  const centerTop = (topPct + bottomPct) / 2;
  const scroll = scrollToMarkerOnMap(
    viewportWidth,
    viewportHeight,
    view.width,
    view.height,
    fit,
    zoom,
    centerLeft,
    centerTop,
  );
  return { zoom, ...scroll };
}