import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type {
  ReferenceEventDetail,
  ReferencePersonDetail,
  ReferencePlaceDetail,
} from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import {
  CHRONOLOGY_JONES_LABEL,
  formatAstronomicalYear,
  formatAstronomicalYearRange,
} from "../../lib/historicalDate";
import { SourceDescription } from "./SourceDescription";
import { Button } from "../ui";

type App = ReturnType<typeof useVersefolioApp>;

export function PersonProfileView({
  entityId,
  app,
  tabs,
}: {
  entityId: string;
  app: App;
  tabs: ResearchTabsApi;
}) {
  const [detail, setDetail] = useState<ReferencePersonDetail | null>(null);
  useEffect(() => {
    void api.referencePersonDetail(entityId).then(setDetail);
  }, [entityId]);
  if (!detail) return <p className="vf-muted">Loading person…</p>;
  const years = formatAstronomicalYearRange(detail.birth_year, detail.death_year);
  const theographic = entityId.startsWith("theo_");
  return (
    <ReferenceProfileShell
      title={detail.display_name}
      subtitle={detail.gender ?? undefined}
      description={detail.description}
      aliases={detail.aliases}
      years={years}
      yearsNote={
        theographic
          ? `${CHRONOLOGY_JONES_LABEL} ISO astronomical years. minYear/maxYear (if shown elsewhere) are verse ranges, not birth/death.`
          : undefined
      }
      sourceAttribution={theographic ? "Theographic Bible Metadata" : undefined}
      scriptureRefs={detail.scripture_refs}
      app={app}
      tabs={tabs}
      onAddToSpace={() => void addRefToSpace(app, "person", detail.id, detail.display_name)}
    />
  );
}

export function PlaceProfileView({
  entityId,
  app,
  tabs,
}: {
  entityId: string;
  app: App;
  tabs: ResearchTabsApi;
}) {
  const [detail, setDetail] = useState<ReferencePlaceDetail | null>(null);
  useEffect(() => {
    void api.referencePlaceDetail(entityId).then(setDetail);
  }, [entityId]);
  if (!detail) return <p className="vf-muted">Loading place…</p>;
  const coords =
    detail.latitude != null && detail.longitude != null
      ? `${detail.latitude.toFixed(2)}°, ${detail.longitude.toFixed(2)}°`
      : undefined;
  const theographic = entityId.startsWith("theo_");
  return (
    <ReferenceProfileShell
      title={detail.display_name}
      subtitle={detail.place_type ?? undefined}
      description={detail.description}
      aliases={detail.aliases}
      years={coords}
      sourceAttribution={theographic ? "Theographic Bible Metadata" : undefined}
      scriptureRefs={detail.scripture_refs}
      app={app}
      tabs={tabs}
      onAddToSpace={() => void addRefToSpace(app, "place", detail.id, detail.display_name)}
      extra={
        detail.latitude != null && detail.longitude != null ? (
          <Button size="sm" variant="ghost" onClick={() => void tabs.openMapTab(detail.id)}>
            Show on map
          </Button>
        ) : null
      }
    />
  );
}

export function EventProfileView({
  entityId,
  app,
  tabs,
}: {
  entityId: string;
  app: App;
  tabs: ResearchTabsApi;
}) {
  const [detail, setDetail] = useState<ReferenceEventDetail | null>(null);
  useEffect(() => {
    void api.referenceEventDetail(entityId).then(setDetail);
  }, [entityId]);
  if (!detail) return <p className="vf-muted">Loading event…</p>;
  const years = formatEventYearsTraditional(detail);
  return (
    <ReferenceProfileShell
      title={detail.title}
      subtitle={detail.date_precision ?? undefined}
      description={detail.description}
      aliases={[]}
      years={years}
      yearsNote={CHRONOLOGY_JONES_LABEL}
      sourceAttribution="Theographic Bible Metadata"
      scriptureRefs={[]}
      app={app}
      tabs={tabs}
      onAddToSpace={() => void addRefToSpace(app, "event", detail.id, detail.title)}
    />
  );
}

function formatEventYearsTraditional(detail: ReferenceEventDetail): string | undefined {
  if (detail.start_year != null) {
    return formatAstronomicalYear(detail.start_year);
  }
  if (detail.start_date_raw) return detail.start_date_raw;
  return undefined;
}

function ReferenceProfileShell({
  title,
  subtitle,
  description,
  aliases,
  years,
  yearsNote,
  sourceAttribution,
  scriptureRefs,
  app,
  tabs,
  onAddToSpace,
  extra,
}: {
  title: string;
  subtitle?: string;
  description?: string | null;
  aliases: string[];
  years?: string;
  yearsNote?: string;
  sourceAttribution?: string;
  scriptureRefs: { osis_id: string; chapter: number; verse: number }[];
  app: App;
  tabs: ResearchTabsApi;
  onAddToSpace: () => void;
  extra?: React.ReactNode;
}) {
  const navigateScripture = (
    target: { editionId?: string; osisId: string; chapter: number; verse: number },
    ev: React.MouseEvent,
  ) => {
    void (async () => {
      const editionId = target.editionId ?? app.editionId;
      const scripture = {
        editionId,
        osisId: target.osisId,
        chapter: target.chapter,
      };
      if (target.editionId) {
        await tabs.openScriptureRef({
          edition_id: editionId,
          osis_id: target.osisId,
          chapter: target.chapter,
          verse: target.verse,
        });
        return;
      }
      if (ev.metaKey || ev.ctrlKey) {
        await tabs.openOrActivate("scripture", { scripture });
      } else {
        await tabs.openOrActivate("scripture", { scripture });
      }
      await app.navigateTo(target.osisId, target.chapter, target.verse);
    })();
  };

  return (
    <article className="explorer-profile">
      <header className="explorer-profile__header">
        <div>
          <h2>{title}</h2>
          {subtitle && <p className="explorer-profile__meta">{subtitle}</p>}
          {years && <p className="explorer-profile__dates">{years}</p>}
          {yearsNote && <p className="explorer-profile__chrono vf-muted vf-small">{yearsNote}</p>}
          {sourceAttribution && (
            <p className="explorer-profile__source vf-muted vf-small">Source: {sourceAttribution}</p>
          )}
        </div>
        <ProfileActions onAdd={onAddToSpace} extra={extra} />
      </header>
      {description && (
        <SourceDescription text={description} onScripture={(t, _l, ev) => navigateScripture(t, ev)} />
      )}
      {aliases.length > 0 && (
        <p className="vf-muted vf-small explorer-profile__aliases">
          Also known as: {aliases.slice(0, 12).join(", ")}
          {aliases.length > 12 ? "…" : ""}
        </p>
      )}
      {scriptureRefs.length > 0 && (
        <section>
          <h3 className="explorer-profile__section">Scripture references</h3>
          <ul className="entity-chip-list">
            {scriptureRefs.slice(0, 40).map((r) => (
              <li key={`${r.osis_id}-${r.chapter}-${r.verse}`}>
                <Button
                  size="sm"
                  variant="ghost"
                  className="entity-chip"
                  onClick={() =>
                    void (async () => {
                      await tabs.openOrActivate("scripture");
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
    </article>
  );
}

function ProfileActions({ onAdd, extra }: { onAdd: () => void; extra?: React.ReactNode }) {
  return (
    <div className="explorer-profile__actions">
      {extra}
      <Button size="sm" variant="primary" onClick={onAdd}>
        Add to Space
      </Button>
    </div>
  );
}

async function addRefToSpace(
  app: App,
  kind: "person" | "place" | "event",
  entityId: string,
  title: string,
) {
  const spaceId = app.activeSpaceId;
  if (!spaceId) {
    app.setCreateSpaceOpen(true);
    app.setToast({ kind: "message", text: "Create or select a Space first." });
    return;
  }
  try {
    await api.spacesAddReferenceItem(spaceId, kind, entityId, title);
    await app.refreshSpaces();
    app.setToast({ kind: "message", text: `Added ${title} to Space.`, tone: "success" });
  } catch (e) {
    app.setToast({ kind: "message", text: String(e), tone: "error" });
  }
}