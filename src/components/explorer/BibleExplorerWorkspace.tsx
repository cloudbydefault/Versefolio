import type { ExplorerSubview } from "../../types";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { Button } from "../ui";
import { ExplorerMapView } from "./ExplorerMapView";
import { ExplorerPeopleView, ExplorerPlacesView } from "./ExplorerBrowseView";
import { ExplorerSearchView } from "./ExplorerSearchView";
import { ExplorerTimelineView } from "./ExplorerTimelineView";

type App = ReturnType<typeof useVersefolioApp>;

const SUBVIEWS: { id: ExplorerSubview; label: string }[] = [
  { id: "people", label: "People" },
  { id: "places", label: "Places" },
  { id: "maps", label: "Maps" },
  { id: "timeline", label: "Timeline" },
  { id: "search", label: "Search" },
];

export function BibleExplorerWorkspace({
  app,
  tabs,
  subview,
  onSubviewChange,
}: {
  app: App;
  tabs: ResearchTabsApi;
  subview: ExplorerSubview;
  onSubviewChange: (v: ExplorerSubview) => void;
}) {
  return (
    <div className="explorer-workspace">
      <nav className="explorer-subnav" aria-label="Bible Explorer sections">
        {SUBVIEWS.map((s) => (
          <Button
            key={s.id}
            size="sm"
            variant={subview === s.id ? "primary" : "ghost"}
            onClick={() => onSubviewChange(s.id)}
          >
            {s.label}
          </Button>
        ))}
      </nav>
      <div className="explorer-workspace__body">
        {subview === "people" && <ExplorerPeopleView tabs={tabs} />}
        {subview === "places" && <ExplorerPlacesView tabs={tabs} />}
        {subview === "maps" && <ExplorerMapView tabs={tabs} app={app} />}
        {subview === "timeline" && <ExplorerTimelineView tabs={tabs} />}
        {subview === "search" && (
          <ExplorerSearchView app={app} tabs={tabs} initialQuery={tabs.explorerStateRef.current.query} />
        )}
      </div>
    </div>
  );
}