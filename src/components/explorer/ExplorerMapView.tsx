import { useEffect, useMemo, useState } from "react";
import { api } from "../../api/client";
import type { ReferencePlaceMapPoint } from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";

function project(lon: number, lat: number, w: number, h: number): { x: number; y: number } {
  const x = ((lon + 180) / 360) * w;
  const y = ((90 - lat) / 180) * h;
  return { x, y };
}

export function ExplorerMapView({
  focusPlaceId,
  tabs,
}: {
  focusPlaceId?: string | null;
  tabs: ResearchTabsApi;
}) {
  const [points, setPoints] = useState<ReferencePlaceMapPoint[]>([]);
  const [busy, setBusy] = useState(true);

  useEffect(() => {
    void api.referencePlacesMapPoints(900).then((rows) => {
      setPoints(rows);
      setBusy(false);
    });
  }, []);

  const focused = useMemo(
    () => (focusPlaceId ? points.find((p) => p.id === focusPlaceId) : undefined),
    [focusPlaceId, points],
  );

  const width = 920;
  const height = 460;

  return (
    <div className="explorer-map">
      <p className="vf-muted vf-small explorer-map__hint">
        Equirectangular plot of biblical places with known coordinates (offline).
      </p>
      {busy ? (
        <p className="vf-muted">Loading map…</p>
      ) : (
        <svg
          className="explorer-map__svg"
          viewBox={`0 0 ${width} ${height}`}
          role="img"
          aria-label="Biblical places map"
        >
          <rect x={0} y={0} width={width} height={height} className="explorer-map__ocean" />
          <g className="explorer-map__graticule">
            {[0, 0.25, 0.5, 0.75, 1].map((t) => (
              <line
                key={`v${t}`}
                x1={t * width}
                y1={0}
                x2={t * width}
                y2={height}
                stroke="currentColor"
                strokeOpacity={0.08}
              />
            ))}
            {[0, 0.33, 0.66, 1].map((t) => (
              <line
                key={`h${t}`}
                x1={0}
                y1={t * height}
                x2={width}
                y2={t * height}
                stroke="currentColor"
                strokeOpacity={0.08}
              />
            ))}
          </g>
          {points.map((p) => {
            const { x, y } = project(p.longitude, p.latitude, width, height);
            const isFocus = p.id === focusPlaceId;
            return (
              <g key={p.id}>
                <circle
                  cx={x}
                  cy={y}
                  r={isFocus ? 7 : 4}
                  className={isFocus ? "explorer-map__point--focus" : "explorer-map__point"}
                  tabIndex={0}
                  role="button"
                  aria-label={p.display_name}
                  onClick={() => void tabs.openPlaceTab(p.id, p.display_name)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      void tabs.openPlaceTab(p.id, p.display_name);
                    }
                  }}
                />
              </g>
            );
          })}
          {focused && (
            <text
              x={12}
              y={height - 16}
              className="explorer-map__label"
            >
              {focused.display_name}
            </text>
          )}
        </svg>
      )}
      {!busy && points.length === 0 && (
        <p className="vf-muted">No geocoded places in the reference corpus.</p>
      )}
    </div>
  );
}