import type { FeatureCollection, Geometry } from "geojson";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { atlasPlaceListLabel } from "../../../lib/atlas/static/atlasPlaceSubtitle";
import { computeSelectionFit } from "../../../lib/atlas/static/atlasSelectionNav";
import { buildGeoMapLabels } from "../../../lib/atlas/static/geoMapLabels";
import { latLonToPercent } from "../../../lib/atlas/static/projection";
import { pickViewForPlaces } from "../../../lib/atlas/static/pickView";
import {
  clusterPlacesByScreenProximity,
  clusterRadiusForZoom,
} from "../../../lib/atlas/static/screenClusterPlaces";
import {
  ATLAS_ZOOM_LEVELS,
  type AtlasZoomLevel,
  displayCanvasSize,
  fitScale,
  nextZoomLevel,
  overviewScroll,
  scrollForZoomAroundCenter,
  scrollPadDimensions,
  resolveViewportDimensions,
} from "../../../lib/atlas/static/viewportZoom";
import type { StaticAtlasView } from "../../../lib/atlas/static/types";
import type { ReferencePlaceMapPoint } from "../../../types";

export function StaticAtlasViewport({
  view,
  views,
  places,
  selectedIds,
  activeId,
  selectedPlaces,
  selectionRevision,
  fitRevision,
  showNames,
  attribution,
  hydroLabels,
  regionLabels,
  onActivate,
  onOpenDetailedMap,
  onFitSelection,
  onImageError,
}: {
  view: StaticAtlasView;
  views: StaticAtlasView[];
  places: ReferencePlaceMapPoint[];
  selectedIds: Set<string>;
  activeId: string | null;
  selectedPlaces: ReferencePlaceMapPoint[];
  selectionRevision: number;
  fitRevision: number;
  showNames: boolean;
  attribution: string;
  hydroLabels: FeatureCollection<Geometry> | null;
  regionLabels: FeatureCollection<Geometry> | null;
  onActivate: (id: string) => void;
  onOpenDetailedMap: (viewId: string) => void;
  onFitSelection: () => void;
  onImageError: () => void;
}) {
  const [zoom, setZoom] = useState<AtlasZoomLevel>(100);
  const [disambig, setDisambig] = useState<{ key: string; places: ReferencePlaceMapPoint[] } | null>(
    null,
  );
  const [groupFilter, setGroupFilter] = useState("");
  const [dragging, setDragging] = useState(false);
  const [measuredSize, setMeasuredSize] = useState({ width: 0, height: 0 });
  const lastValidSizeRef = useRef({ width: 0, height: 0 });
  const viewportRef = useRef<HTMLDivElement>(null);
  const dragRef = useRef<{ x: number; y: number; sl: number; st: number } | null>(null);
  const pendingScrollRef = useRef<{ scrollLeft: number; scrollTop: number } | null>(null);

  const viewportSize = useMemo(
    () => resolveViewportDimensions(measuredSize, lastValidSizeRef.current),
    [measuredSize],
  );

  const fit = useMemo(() => {
    return fitScale(view.width, view.height, viewportSize.width, viewportSize.height);
  }, [view.height, view.width, viewportSize.height, viewportSize.width]);

  const canvas = useMemo(() => {
    if (fit <= 0) return { width: 0, height: 0 };
    return displayCanvasSize(view.width, view.height, fit, zoom);
  }, [fit, view.height, view.width, zoom]);

  const stacks = useMemo(() => {
    if (canvas.width <= 0) return [];
    const radius = clusterRadiusForZoom(zoom, view.tier);
    return clusterPlacesByScreenProximity(
      places,
      view.bounds,
      canvas.width,
      canvas.height,
      radius,
    );
  }, [canvas.height, canvas.width, places, view.bounds, view.tier, zoom]);

  const geoLabels = useMemo(() => {
    if (!hydroLabels || !regionLabels || canvas.width <= 0) return [];
    return buildGeoMapLabels(view, canvas.width, canvas.height, hydroLabels, regionLabels, zoom);
  }, [canvas.height, canvas.width, hydroLabels, regionLabels, view, zoom]);

  const pad = useMemo(
    () => scrollPadDimensions(canvas.width, canvas.height, viewportSize.width, viewportSize.height),
    [canvas.height, canvas.width, viewportSize.height, viewportSize.width],
  );

  const measureViewport = useCallback(() => {
    const el = viewportRef.current;
    if (!el) return;
    const measured = { width: el.clientWidth, height: el.clientHeight };
    if (measured.width > 0 && measured.height > 0) {
      lastValidSizeRef.current = measured;
    }
    setMeasuredSize(measured);
  }, []);

  useEffect(() => {
    const el = viewportRef.current;
    if (!el) return;
    const ro = new ResizeObserver(() => measureViewport());
    ro.observe(el);
    measureViewport();
    return () => ro.disconnect();
  }, [measureViewport]);

  const applyOverview = useCallback(() => {
    pendingScrollRef.current = overviewScroll();
  }, []);

  useEffect(() => {
    setDisambig(null);
    setGroupFilter("");
  }, [view.id]);

  useLayoutEffect(() => {
    const vp = viewportRef.current;
    const pending = pendingScrollRef.current;
    if (!vp || !pending) return;
    vp.scrollLeft = pending.scrollLeft;
    vp.scrollTop = pending.scrollTop;
    pendingScrollRef.current = null;
  }, [zoom, canvas.width, canvas.height, pad.padWidth, pad.padHeight, view.id, viewportSize.width]);

  const applyZoom = useCallback(
    (newZoom: AtlasZoomLevel) => {
      const vp = viewportRef.current;
      if (!vp || newZoom === zoom || viewportSize.width <= 0) return;
      pendingScrollRef.current = scrollForZoomAroundCenter(
        vp.clientWidth,
        vp.clientHeight,
        vp.scrollLeft,
        vp.scrollTop,
        view.width,
        view.height,
        fit,
        zoom,
        newZoom,
      );
      setZoom(newZoom);
    },
    [fit, view.height, view.width, viewportSize.width, zoom],
  );

  const resetView = () => {
    setZoom(100);
    setDisambig(null);
    applyOverview();
  };

  useEffect(() => {
    if (selectedPlaces.length === 0 || viewportSize.width <= 0 || fit <= 0) return;
    const layout = computeSelectionFit(
      selectedPlaces,
      view,
      viewportSize.width,
      viewportSize.height,
    );
    setZoom(layout.zoom);
    pendingScrollRef.current = {
      scrollLeft: layout.scrollLeft,
      scrollTop: layout.scrollTop,
    };
  }, [
    selectionRevision,
    fitRevision,
    selectedPlaces,
    view,
    viewportSize.width,
    viewportSize.height,
    fit,
  ]);

  const onPointerDown = (e: React.PointerEvent) => {
    if (e.button !== 0) return;
    const t = e.target as HTMLElement;
    if (t.closest(".static-atlas__marker") || t.closest(".static-atlas__disambig")) return;
    const vp = viewportRef.current;
    if (!vp) return;
    dragRef.current = { x: e.clientX, y: e.clientY, sl: vp.scrollLeft, st: vp.scrollTop };
    setDragging(true);
    vp.setPointerCapture(e.pointerId);
  };

  const onPointerMove = (e: React.PointerEvent) => {
    const drag = dragRef.current;
    const vp = viewportRef.current;
    if (!drag || !vp) return;
    vp.scrollLeft = drag.sl - (e.clientX - drag.x);
    vp.scrollTop = drag.st - (e.clientY - drag.y);
  };

  const endDrag = (e: React.PointerEvent) => {
    if (!dragRef.current) return;
    dragRef.current = null;
    setDragging(false);
    viewportRef.current?.releasePointerCapture(e.pointerId);
  };

  const handleStackClick = (stack: (typeof stacks)[0]) => {
    const inSelection = stack.places.filter((p) => selectedIds.has(p.id));
    if (stack.places.length === 1) {
      setDisambig(null);
      onActivate(stack.places[0]!.id);
      return;
    }
    if (inSelection.length === 1) {
      setDisambig(null);
      onActivate(inSelection[0]!.id);
      return;
    }
    if (inSelection.length > 1) {
      setGroupFilter("");
      setDisambig({ key: stack.key, places: inSelection });
      return;
    }
  };

  const detailedMapForGroup = disambig
    ? pickViewForPlaces(disambig.places, views)
    : null;

  const filteredGroupPlaces =
    disambig?.places.filter((p) =>
      p.display_name.toLowerCase().includes(groupFilter.trim().toLowerCase()),
    ) ?? [];

  return (
    <figure className="static-atlas__figure">
      <div className="static-atlas__zoom-bar" role="toolbar" aria-label="Map zoom">
        <button
          type="button"
          className="vf-btn vf-btn--ghost vf-btn--sm"
          onClick={() => applyZoom(nextZoomLevel(zoom, -1))}
          disabled={zoom === ATLAS_ZOOM_LEVELS[0]}
        >
          Zoom out
        </button>
        <span className="static-atlas__zoom-label vf-small vf-muted" aria-live="polite">
          {zoom}%
        </span>
        <button
          type="button"
          className="vf-btn vf-btn--ghost vf-btn--sm"
          onClick={() => applyZoom(nextZoomLevel(zoom, 1))}
          disabled={zoom === ATLAS_ZOOM_LEVELS[ATLAS_ZOOM_LEVELS.length - 1]}
        >
          Zoom in
        </button>
        <button
          type="button"
          className="vf-btn vf-btn--ghost vf-btn--sm"
          onClick={onFitSelection}
          disabled={selectedPlaces.length === 0}
        >
          Fit selection
        </button>
        <button type="button" className="vf-btn vf-btn--ghost vf-btn--sm" onClick={resetView}>
          Reset view
        </button>
      </div>
      <div
        ref={viewportRef}
        className={`static-atlas__viewport${dragging ? " static-atlas__viewport--dragging" : ""}`}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={endDrag}
        onPointerCancel={endDrag}
      >
        <div
          className="static-atlas__scrollpad"
          style={{
            width: Math.max(pad.padWidth, viewportSize.width),
            height: Math.max(pad.padHeight, viewportSize.height),
          }}
        >
          {fit > 0 && (
          <div
            className="static-atlas__stage"
            style={{
              left: pad.offsetX,
              top: pad.offsetY,
              width: canvas.width,
              height: canvas.height,
            }}
          >
            <img
              className="static-atlas__image"
              src={view.image}
              width={canvas.width}
              height={canvas.height}
              draggable={false}
              alt={`${view.label} map`}
              onError={onImageError}
            />
            <div className="static-atlas__geo-labels" aria-hidden="false">
              {geoLabels.map((lbl) => (
                <span
                  key={lbl.id}
                  className={`static-atlas__geo-label ${lbl.className}`}
                  style={{ left: lbl.leftPx, top: lbl.topPx, fontSize: lbl.fontSize }}
                >
                  {lbl.text}
                </span>
              ))}
            </div>
            <div className="static-atlas__markers" aria-label="Biblical place markers">
              {stacks.map((stack) => {
                const { leftPct, topPct } = latLonToPercent(
                  stack.latitude,
                  stack.longitude,
                  view.bounds,
                );
                const representative =
                  stack.places.find((p) => p.id === activeId) ??
                  stack.places.find((p) => selectedIds.has(p.id)) ??
                  stack.places[0]!;
                const uncertain =
                  representative.confidence != null && representative.confidence < 0.5;
                const isSelected = stack.places.some((p) => selectedIds.has(p.id));
                const isFocus = stack.places.some((p) => p.id === activeId);
                const isOverlayOnly = isSelected
                  ? false
                  : stack.places.every((p) => !selectedIds.has(p.id));
                const showName =
                  showNames &&
                  (isSelected || stack.places.length === 1) &&
                  (isSelected || stack.places.length === 1);
                const multi = stack.places.length > 1;
                const labelInfo = atlasPlaceListLabel(representative);
                return (
                  <div
                    key={stack.key}
                    className="static-atlas__marker-wrap"
                    style={{ left: `${leftPct}%`, top: `${topPct}%` }}
                  >
                    <button
                      type="button"
                      className={[
                        "static-atlas__marker",
                        isFocus ? "static-atlas__marker--focus" : "",
                        isSelected ? "static-atlas__marker--search" : "",
                        uncertain ? "static-atlas__marker--uncertain" : "",
                        isOverlayOnly ? "static-atlas__marker--overlay" : "",
                        multi ? "static-atlas__marker--stack" : "",
                      ]
                        .filter(Boolean)
                        .join(" ")}
                      title={
                        multi
                          ? `${stack.places.length} places`
                          : representative.display_name
                      }
                      aria-label={
                        multi
                          ? `${stack.places.length} places at this location`
                          : representative.display_name
                      }
                      onClick={(e) => {
                        e.stopPropagation();
                        handleStackClick(stack);
                      }}
                    >
                      {multi && (
                        <span className="static-atlas__marker-count" aria-hidden>
                          {stack.places.length}
                        </span>
                      )}
                      {showName && (
                        <span className="static-atlas__marker-label">
                          <span className="static-atlas__marker-label-title">{labelInfo.title}</span>
                          {labelInfo.subtitle && isSelected && (
                            <span className="static-atlas__marker-label-sub vf-small vf-muted">
                              {labelInfo.subtitle}
                            </span>
                          )}
                        </span>
                      )}
                    </button>
                    {disambig?.key === stack.key && (
                      <div className="static-atlas__disambig" role="dialog" aria-label="Place group">
                        <input
                          type="search"
                          className="vf-input static-atlas__disambig-search"
                          placeholder="Filter places…"
                          value={groupFilter}
                          onChange={(e) => setGroupFilter(e.target.value)}
                        />
                        <ul role="listbox">
                          {filteredGroupPlaces.map((p) => (
                            <li key={p.id}>
                              <button
                                type="button"
                                onClick={() => {
                                  setDisambig(null);
                                  onActivate(p.id);
                                }}
                              >
                                {atlasPlaceListLabel(p).title}
                              </button>
                            </li>
                          ))}
                        </ul>
                        {detailedMapForGroup && detailedMapForGroup.id !== view.id && (
                          <button
                            type="button"
                            className="vf-btn vf-btn--ghost vf-btn--sm static-atlas__disambig-map"
                            onClick={() => {
                              onOpenDetailedMap(detailedMapForGroup.id);
                              setDisambig(null);
                            }}
                          >
                            Open {detailedMapForGroup.label}
                          </button>
                        )}
                        <button
                          type="button"
                          className="vf-muted vf-btn vf-btn--ghost vf-btn--sm"
                          onClick={() => setDisambig(null)}
                        >
                          Close
                        </button>
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>
          )}
        </div>
      </div>
      <figcaption className="static-atlas__caption vf-small vf-muted">
        {view.label} · {attribution}
      </figcaption>
    </figure>
  );
}