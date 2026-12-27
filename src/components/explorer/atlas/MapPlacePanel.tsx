import { useEffect, useState } from "react";
import { api } from "../../../api/client";
import {
  isSymbolicRomeBabylon,
  sourceDatasetLabel,
} from "../../../lib/atlas/static/atlasPlaceSubtitle";
import type { ReferencePlaceDetail } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { Button } from "../../ui";

type App = ReturnType<typeof useVersefolioApp>;

export function MapPlacePanel({
  placeId,
  app,
  tabs,
  onClose,
  onFit,
}: {
  placeId: string;
  app: App;
  tabs: ResearchTabsApi;
  onClose: () => void;
  onFit: () => void;
}) {
  const [detail, setDetail] = useState<ReferencePlaceDetail | null>(null);

  useEffect(() => {
    void api.referencePlaceDetail(placeId).then(setDetail);
  }, [placeId]);

  if (!detail) return <p className="vf-muted vf-small">Loading place…</p>;

  const description = detail.description?.trim();

  return (
    <aside className="atlas-place-panel" aria-label="Selected place">
      <header className="atlas-place-panel__head">
        <h3>{detail.display_name}</h3>
        <Button variant="ghost" size="sm" onClick={onClose} aria-label="Close panel">
          ×
        </Button>
      </header>
      {detail.place_type && <p className="vf-muted vf-small">{detail.place_type}</p>}
      {description ? (
        <p className="atlas-place-panel__description">{description}</p>
      ) : (
        <p className="vf-muted vf-small">No description in the reference record for this place.</p>
      )}
      {detail.latitude != null &&
        detail.longitude != null &&
        isSymbolicRomeBabylon({
          display_name: detail.display_name,
          latitude: detail.latitude,
          longitude: detail.longitude,
        }) && (
          <p className="vf-small biblical-atlas__disambig-note" role="note">
            This OpenBible row is geocoded near Rome (symbolic “Babylon” in some New Testament
            passages), not the historical city in Mesopotamia.
          </p>
        )}
      {detail.aliases.length > 0 && (
        <p className="vf-small">
          Also: {detail.aliases.slice(0, 8).join(", ")}
          {detail.aliases.length > 8 ? "…" : ""}
        </p>
      )}
      {detail.latitude != null && detail.longitude != null && (
        <p className="vf-mono vf-small">
          {detail.latitude.toFixed(4)}°, {detail.longitude.toFixed(4)}°
        </p>
      )}
      <p className="vf-muted vf-small">
        Source: {sourceDatasetLabel(detail.source_dataset)}
        {detail.confidence != null && detail.confidence < 0.5 && " · uncertain identification"}
      </p>
      {detail.scripture_refs.length > 0 && (
        <section>
          <h4 className="atlas-place-panel__section">Scripture</h4>
          <ul className="entity-chip-list">
            {detail.scripture_refs.slice(0, 16).map((r) => (
              <li key={`${r.osis_id}-${r.chapter}-${r.verse}`}>
                <Button
                  size="sm"
                  variant="ghost"
                  className="entity-chip"
                  onClick={(ev) =>
                    void (async () => {
                      if (ev.metaKey || ev.ctrlKey) {
                        await tabs.openOrActivate("scripture", {
                          scripture: {
                            editionId: app.editionId,
                            osisId: r.osis_id,
                            chapter: r.chapter,
                          },
                        });
                      } else {
                        await tabs.openOrActivate("scripture");
                      }
                      await app.navigateTo(r.osis_id, r.chapter, r.verse);
                    })()
                  }
                >
                  {r.osis_id} {r.chapter}:{r.verse}
                </Button>
              </li>
            ))}
          </ul>
        </section>
      )}
      <div className="atlas-place-panel__actions">
        <Button size="sm" variant="primary" onClick={() => void tabs.openPlaceTab(detail.id, detail.display_name)}>
          Full profile
        </Button>
        <Button size="sm" variant="ghost" onClick={onFit}>
          Fit selection
        </Button>
        <Button
          size="sm"
          variant="ghost"
          onClick={() => void addPlaceToSpace(app, detail.id, detail.display_name)}
        >
          Add to Space
        </Button>
      </div>
    </aside>
  );
}

async function addPlaceToSpace(app: App, entityId: string, title: string) {
  const spaceId = app.activeSpaceId;
  if (!spaceId) {
    app.setCreateSpaceOpen(true);
    app.setToast({ kind: "message", text: "Create or select a Space first." });
    return;
  }
  await api.spacesAddReferenceItem(spaceId, "place", entityId, title);
  await app.refreshSpaces();
  app.setToast({ kind: "message", text: `Added ${title} to Space.`, tone: "success" });
}