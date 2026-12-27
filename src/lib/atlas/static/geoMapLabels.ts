import type { FeatureCollection, Geometry } from "geojson";
import { layoutScreenLabels } from "../atlasScreenLabels";
import type { LabelBox } from "../labels";
import type { StaticAtlasView } from "./types";
import { latLonToPercent } from "./projection";

export type MapGeoLabel = {
  id: string;
  text: string;
  leftPx: number;
  topPx: number;
  className: string;
  fontSize: number;
};

export function buildGeoMapLabels(
  view: StaticAtlasView,
  canvasWidth: number,
  canvasHeight: number,
  hydro: FeatureCollection<Geometry>,
  regions: FeatureCollection<Geometry>,
  zoomPercent: number,
): MapGeoLabel[] {
  if (canvasWidth <= 0 || canvasHeight <= 0) return [];

  const isWorld = view.id === "world";
  const minZoom = isWorld ? 100 : 80;
  if (zoomPercent < minZoom && isWorld) return [];

  const placed: LabelBox[] = [];
  const positions = new Map<string, { sx: number; sy: number }>();
  const candidates: Parameters<typeof layoutScreenLabels>[0] = [];
  const maxLabels = view.tier === "study" ? 18 : isWorld ? 8 : 12;

  const addFrom = (
    fc: FeatureCollection<Geometry>,
    prefix: string,
    priority: number,
    fontSize: number,
    className: string,
    transform?: (name: string) => string,
  ) => {
    fc.features.forEach((f, i) => {
      if (f.geometry?.type !== "Point") return;
      const [lon, lat] = f.geometry.coordinates as [number, number];
      const b = view.bounds;
      if (lon < b.west || lon > b.east || lat < b.south || lat > b.north) return;
      const { leftPct, topPct } = latLonToPercent(lat, lon, b);
      const sx = (leftPct / 100) * canvasWidth;
      const sy = (topPct / 100) * canvasHeight;
      const name = (f.properties as { name?: string })?.name ?? "";
      if (!name) return;
      const id = `${prefix}:${i}`;
      positions.set(id, { sx, sy });
      candidates.push({
        id,
        text: transform ? transform(name) : name,
        priority,
        fontSize,
        className,
      });
    });
  };

  addFrom(hydro, "hydro", 28, 12, "atlas-map__hydro-label");
  if (zoomPercent >= 90 || !isWorld) {
    addFrom(regions, "region", 22, 11, "atlas-map__region-label", (n) => n.toUpperCase());
  }

  const laid = layoutScreenLabels(candidates, positions, placed, {
    offsetX: 4,
    offsetY: -2,
    maxLabels,
  });

  return laid.map((l) => ({
    id: l.id,
    text: l.text,
    leftPx: l.sx,
    topPx: l.sy,
    className: l.className,
    fontSize: l.fontSize,
  }));
}