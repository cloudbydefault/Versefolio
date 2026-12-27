import { useMemo } from "react";
import type { ReferencePlaceMapPoint } from "../../../types";
import { atlasPlaceListLabel } from "../../../lib/atlas/static/atlasPlaceSubtitle";
import {
  PLACE_TYPE_FILTERS,
  type PlaceTypeFilterId,
  placeMatchesTypeFilter,
} from "../../../lib/atlas/static/atlasPlaceTypeFilter";
import { Button } from "../../ui";

export function AtlasPlacePicker({
  places,
  listQuery,
  onListQueryChange,
  typeFilter,
  onTypeFilterChange,
  checkedIds,
  onToggleChecked,
  onClearSelection,
  activeId,
  onSetActive,
  studyPlaceIds,
  showUncertain,
}: {
  places: ReferencePlaceMapPoint[];
  listQuery: string;
  onListQueryChange: (q: string) => void;
  typeFilter: PlaceTypeFilterId;
  onTypeFilterChange: (id: PlaceTypeFilterId) => void;
  checkedIds: Set<string>;
  onToggleChecked: (id: string, checked: boolean) => void;
  onClearSelection: () => void;
  activeId: string | null;
  onSetActive: (id: string | null) => void;
  studyPlaceIds: Set<string>;
  showUncertain: boolean;
}) {
  const sorted = useMemo(
    () => [...places].sort((a, b) => a.display_name.localeCompare(b.display_name)),
    [places],
  );

  const filtered = useMemo(() => {
    const q = listQuery.trim().toLowerCase();
    return sorted.filter((p) => {
      if (!showUncertain && p.confidence != null && p.confidence < 0.5) return false;
      if (!placeMatchesTypeFilter(p.place_type, typeFilter)) return false;
      if (!q) return true;
      return (
        p.display_name.toLowerCase().includes(q) ||
        (p.description?.toLowerCase().includes(q) ?? false) ||
        (p.place_type?.toLowerCase().includes(q) ?? false)
      );
    });
  }, [sorted, listQuery, typeFilter, showUncertain]);

  return (
    <aside className="atlas-place-picker" aria-label="Biblical places">
      <div className="atlas-place-picker__head">
        <input
          type="search"
          className="vf-input atlas-place-picker__search"
          placeholder="Search names, aliases in results…"
          value={listQuery}
          onChange={(e) => onListQueryChange(e.target.value)}
          aria-label="Search place list"
        />
        <label className="vf-small">
          <span className="vf-muted">Type</span>
          <select
            className="vf-select atlas-place-picker__type"
            value={typeFilter}
            onChange={(e) => onTypeFilterChange(e.target.value as PlaceTypeFilterId)}
          >
            {PLACE_TYPE_FILTERS.map((f) => (
              <option key={f.id} value={f.id}>
                {f.label}
              </option>
            ))}
          </select>
        </label>
        <p className="vf-small vf-muted atlas-place-picker__count" aria-live="polite">
          {checkedIds.size > 0 ? `${checkedIds.size} selected` : "No places selected"}
          {checkedIds.size > 0 && (
            <Button variant="ghost" size="sm" type="button" onClick={onClearSelection}>
              Clear selection
            </Button>
          )}
        </p>
      </div>
      <ul className="atlas-place-picker__list" role="listbox" aria-multiselectable="true">
        {filtered.map((p) => {
          const { title, subtitle } = atlasPlaceListLabel(p);
          const uncertain = p.confidence != null && p.confidence < 0.5;
          const checked = checkedIds.has(p.id);
          const isActive = activeId === p.id;
          const isStudy = studyPlaceIds.has(p.id);
          return (
            <li key={p.id}>
              <div
                className={`atlas-place-picker__row${isActive ? " atlas-place-picker__row--active" : ""}`}
              >
                <label className="atlas-place-picker__check">
                  <input
                    type="checkbox"
                    checked={checked}
                    onChange={(e) => onToggleChecked(p.id, e.target.checked)}
                  />
                  <span className="sr-only">Select {title}</span>
                </label>
                <button
                  type="button"
                  className="atlas-place-picker__label"
                  onClick={() => onSetActive(p.id)}
                >
                  <span className="atlas-place-picker__title">{title}</span>
                  {subtitle && (
                    <span className="atlas-place-picker__subtitle vf-muted vf-small">{subtitle}</span>
                  )}
                  {uncertain && <span className="atlas-place-picker__tag vf-muted">Uncertain</span>}
                  {isStudy && <span className="biblical-atlas__study-tag">Passage</span>}
                </button>
              </div>
            </li>
          );
        })}
      </ul>
      {filtered.length === 0 && (
        <p className="vf-muted vf-small atlas-place-picker__empty">No places match this filter.</p>
      )}
    </aside>
  );
}