import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type {
  ReferenceEventDetail,
  ReferencePersonDetail,
  ReferencePlaceDetail,
} from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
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
  return (
    <ReferenceProfileShell
      title={detail.display_name}
      subtitle={detail.gender ?? undefined}
      description={detail.description}
      aliases={detail.aliases}
      years={
        detail.birth_year || detail.death_year
          ? `${detail.birth_year ?? "?"} – ${detail.death_year ?? "?"}`
          : undefined
      }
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
  return (
    <ReferenceProfileShell
      title={detail.display_name}
      subtitle={detail.place_type ?? undefined}
      description={detail.description}
      aliases={detail.aliases}
      years={coords}
      scriptureRefs={detail.scripture_refs}
      app={app}
      tabs={tabs}
      onAddToSpace={() => void addRefToSpace(app, "place", detail.id, detail.display_name)}
      extra={
        detail.latitude != null && detail.longitude != null ? (
          <Button
            size="sm"
            variant="ghost"
            onClick={() => void tabs.openMapTab(detail.id)}
          >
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
  return (
    <ReferenceProfileShell
      title={detail.title}
      subtitle={detail.date_precision ?? undefined}
      description={detail.description}
      aliases={[]}
      years={
        detail.start_year != null
          ? `${detail.start_year}${detail.end_year && detail.end_year !== detail.start_year ? ` – ${detail.end_year}` : ""}`
          : undefined
      }
      scriptureRefs={[]}
      app={app}
      tabs={tabs}
      onAddToSpace={() => void addRefToSpace(app, "event", detail.id, detail.title)}
    />
  );
}

function ReferenceProfileShell({
  title,
  subtitle,
  description,
  aliases,
  years,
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
  scriptureRefs: { osis_id: string; chapter: number; verse: number }[];
  app: App;
  tabs: ResearchTabsApi;
  onAddToSpace: () => void;
  extra?: React.ReactNode;
}) {
  return (
    <article className="explorer-profile">
      <header className="explorer-profile__header">
        <div>
          <h2>{title}</h2>
          {subtitle && <p className="explorer-profile__meta">{subtitle}</p>}
          {years && <p className="explorer-profile__meta vf-mono">{years}</p>}
        </div>
        <ProfileActions onAdd={onAddToSpace} extra={extra} />
      </header>
      {description && <p className="explorer-profile__desc">{description}</p>}
      {aliases.length > 0 && (
        <p className="vf-muted vf-small">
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