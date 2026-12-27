import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { BiblicalAtlas } from "./components/explorer/atlas/BiblicalAtlas";
import type { ResearchTabsApi } from "./hooks/useResearchTabs";
import type { ReferencePlaceMapPoint } from "./types";
import "./styles/app.css";

const tabsStub = {
  openEventTab: async () => "",
  openPlaceTab: async () => "",
  openPersonTab: async () => "",
  openMapTab: async () => "",
  openSpaceTab: async () => "",
  openExplorerSubview: async () => "",
  navigateVfUri: async () => {},
} as unknown as ResearchTabsApi;

function Harness() {
  const [places, setPlaces] = useState<ReferencePlaceMapPoint[] | null>(null);
  useEffect(() => {
    void fetch("/testdata/atlas-map-points.json")
      .then((r) => r.json())
      .then(setPlaces);
  }, []);
  if (!places) return <p className="vf-muted">Loading atlas snapshot data…</p>;
  return (
    <div className="biblical-atlas biblical-atlas--snapshot">
      <BiblicalAtlas
        tabs={tabsStub}
        placesOverride={places}
        snapshotMode
      />
    </div>
  );
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <Harness />
  </StrictMode>,
);