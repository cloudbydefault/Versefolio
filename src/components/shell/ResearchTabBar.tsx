import { Plus, X } from "lucide-react";
import type { ResearchTabsApi } from "../../hooks/useResearchTabs";
import { Button } from "../ui";

export function ResearchTabBar({ tabs }: { tabs: ResearchTabsApi }) {
  return (
    <div className="research-tab-bar" role="tablist" aria-label="Research tabs">
      <div className="research-tab-bar__scroll">
        {tabs.tabs.map((tab, idx) => {
          const active = tab.id === tabs.activeTabId;
          return (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={active}
              className={`research-tab${active ? " research-tab--active" : ""}`}
              title={`${tab.title} (⌥${idx + 1})`}
              onClick={() => void tabs.switchToTab(tab.id)}
              onContextMenu={(e) => {
                e.preventDefault();
                if (tab.id === tabs.activeTabId) void tabs.closeActiveTab();
                else void tabs.switchToTab(tab.id);
              }}
            >
              <span className="research-tab__label">{tab.title}</span>
              <span
                className="research-tab__close"
                role="button"
                tabIndex={-1}
                aria-label={`Close ${tab.title}`}
                onClick={(e) => {
                  e.stopPropagation();
                  if (tab.id === tabs.activeTabId) void tabs.closeActiveTab();
                  else {
                    void tabs.switchToTab(tab.id).then(() => tabs.closeActiveTab());
                  }
                }}
              >
                <X size={12} />
              </span>
            </button>
          );
        })}
      </div>
      <Button
        variant="ghost"
        size="icon"
        className="research-tab-bar__new"
        aria-label="New tab"
        title="New tab (⌘T)"
        onClick={() => void tabs.newTab()}
      >
        <Plus size={14} />
      </Button>
    </div>
  );
}