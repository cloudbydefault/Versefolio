import { Component, type ErrorInfo, type ReactNode } from "react";
import type { ReferencePlaceMapPoint } from "../../../types";
import type { ResearchTabsApi } from "../../../hooks/useResearchTabs";
import type { useVersefolioApp } from "../../../hooks/useVersefolioApp";
import { AtlasPlaceListFallback } from "./AtlasPlaceListFallback";

type App = ReturnType<typeof useVersefolioApp>;

type Props = {
  children: ReactNode;
  tabs: ResearchTabsApi;
  app?: App;
  places: ReferencePlaceMapPoint[];
  search: string;
  onSearchChange: (q: string) => void;
  selectedId: string | null;
  onSelectPlace: (id: string | null) => void;
  studyPlaceIds: Set<string>;
};

type State = { error: Error | null };

let lastReportedAtlasError: string | null = null;

function reportAtlasError(error: Error, info: ErrorInfo) {
  const key = `${error.message}\n${info.componentStack ?? ""}`;
  if (lastReportedAtlasError === key) return;
  lastReportedAtlasError = key;
  console.error("[Biblical Atlas]", error, info.componentStack);
}

export class AtlasErrorBoundary extends Component<Props, State> {
  state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    reportAtlasError(error, info);
  }

  render() {
    if (this.state.error) {
      return (
        <AtlasPlaceListFallback
          places={this.props.places}
          search={this.props.search}
          onSearchChange={this.props.onSearchChange}
          selectedId={this.props.selectedId}
          onSelectPlace={this.props.onSelectPlace}
          studyPlaceIds={this.props.studyPlaceIds}
          errorMessage={`The map could not be displayed (${this.state.error.message}).`}
          tabs={this.props.tabs}
          app={this.props.app}
        />
      );
    }
    return this.props.children;
  }
}