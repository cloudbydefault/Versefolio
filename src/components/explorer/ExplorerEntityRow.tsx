import { plainTextFromSourceMarkdown } from "./SourceDescription";
import type { ReferenceSearchHit } from "../../types";
import { ChevronRight, MapPin, User, Users } from "lucide-react";

function kindIcon(kind: string) {
  if (kind === "place") return <MapPin size={14} aria-hidden />;
  if (kind === "people_group") return <Users size={14} aria-hidden />;
  return <User size={14} aria-hidden />;
}

export function ExplorerEntityRow({
  hit,
  onOpen,
}: {
  hit: ReferenceSearchHit;
  onOpen: () => void;
}) {
  return (
    <button type="button" className="explorer-entity-row" onClick={onOpen}>
      <span className="explorer-entity-row__icon" aria-hidden>
        {kindIcon(hit.entity_kind)}
      </span>
      <span className="explorer-entity-row__body">
        <span className="explorer-entity-row__title">{hit.title}</span>
        {(hit.subtitle || hit.match_note) && (
          <span className="explorer-entity-row__sub">
            {hit.subtitle}
            {hit.subtitle && hit.match_note ? " · " : ""}
            {hit.match_note}
          </span>
        )}
        {hit.snippet && (
          <span className="explorer-entity-row__snippet">
            {plainTextFromSourceMarkdown(hit.snippet)}
          </span>
        )}
      </span>
      <span className="explorer-entity-row__meta">
        {hit.source_label && <span className="vf-badge vf-badge--match">{hit.source_label}</span>}
        {hit.has_map && <span className="vf-muted vf-small">Map</span>}
        <ChevronRight size={14} aria-hidden />
      </span>
    </button>
  );
}