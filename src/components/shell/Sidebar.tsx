import {
  BookOpen,
  ChevronDown,
  ChevronRight,
  FolderKanban,
  Plus,
  Search,
  Tags,
  ScrollText,
} from "lucide-react";
import { useState } from "react";
import { useTheme } from "../../hooks/useTheme";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import type { SpaceSummary } from "../../types";
import { Button } from "../ui";
import type { AnnotationOperationApi } from "../../hooks/useAnnotationOperation";
import { operationKindLabel } from "../../hooks/useAnnotationOperation";
import { AnnotationOperationPanel } from "./AnnotationOperationPanel";
import { LibraryFooter } from "./LibraryFooter";
import { SpaceContextMenu } from "./SpaceContextMenu";

type App = ReturnType<typeof useVersefolioApp>;

export function Sidebar({
  app,
  annotationOp,
}: {
  app: App;
  annotationOp: AnnotationOperationApi;
}) {
  const { progress, running } = annotationOp;
  const sidebarOp =
    running && progress && app.centerView !== "about" ? progress : null;
  const { theme, setTheme } = useTheme();
  const [spacesOpen, setSpacesOpen] = useState(true);
  const [ctx, setCtx] = useState<{ space: SpaceSummary; x: number; y: number } | null>(
    null,
  );

  return (
    <aside className="sidebar">
      <div className="sidebar__drag" data-tauri-drag-region />
      <div className="sidebar__brand" data-tauri-drag-region>
        <ScrollText size={16} strokeWidth={1.75} aria-hidden />
        Versefolio
      </div>

      <div className="sidebar__scroll">
        <nav className="sidebar__section" aria-label="Primary">
          <SidebarLink
            icon={<Search size={16} />}
            label="Search"
            current={app.centerView === "search"}
            onClick={() => app.setCenterView("search")}
          />
          <SidebarLink
            icon={<BookOpen size={16} />}
            label="Scripture"
            current={app.centerView === "scripture"}
            onClick={() => app.setCenterView("scripture")}
          />
          <SidebarLink
            icon={<BookOpen size={16} />}
            label="Lexicon"
            current={app.centerView === "lexicon"}
            onClick={() => app.setCenterView("lexicon")}
          />
          <SidebarLink
            icon={<Tags size={16} />}
            label="All tags"
            current={app.centerView === "tags"}
            onClick={() => app.setCenterView("tags")}
          />
        </nav>

        <div className="sidebar__section">
          <button
            type="button"
            className="sidebar__section-toggle"
            onClick={() => setSpacesOpen((v) => !v)}
            aria-expanded={spacesOpen}
          >
            <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
              <FolderKanban size={14} />
              My Spaces
            </span>
            {spacesOpen ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
          </button>

          {spacesOpen && (
            <div style={{ marginTop: 4 }}>
              <Button
                variant="ghost"
                size="sm"
                style={{ width: "100%", justifyContent: "flex-start", marginBottom: 4 }}
                onClick={() => app.setCreateSpaceOpen(true)}
              >
                <Plus size={14} />
                New Space
              </Button>
              {app.spaces.length === 0 ? (
                <p style={{ padding: "8px 12px", color: "var(--color-text-tertiary)", fontSize: 12 }}>
                  Create a Space to collect passages while you read or search.
                </p>
              ) : (
                app.spaces.map((space) => (
                  <div key={space.id}>
                    <button
                      type="button"
                      className={`space-row ${app.dragOverSpaceId === space.id ? "space-row--drop" : ""}`}
                      aria-selected={app.activeSpaceId === space.id}
                      onClick={() => app.selectSpace(space.id)}
                      onContextMenu={(e) => {
                        e.preventDefault();
                        setCtx({ space, x: e.clientX, y: e.clientY });
                      }}
                      onDragOver={(e) => {
                        if (e.dataTransfer.types.includes(app.DND_MIME)) {
                          e.preventDefault();
                          app.setDragOverSpaceId(space.id);
                        }
                      }}
                      onDragLeave={() => app.setDragOverSpaceId(null)}
                      onDrop={(e) => {
                        e.preventDefault();
                        const data = e.dataTransfer.getData(app.DND_MIME);
                        if (data) void app.onDropSpace(space.id, data);
                      }}
                    >
                      <FolderKanban size={14} strokeWidth={1.75} aria-hidden />
                      <span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                        {space.name}
                      </span>
                      <span className="space-row__meta">{space.item_count}</span>
                    </button>
                  </div>
                ))
              )}
            </div>
          )}
        </div>
      </div>

      {sidebarOp && (
        <div className="sidebar__annotation-op" aria-label={operationKindLabel(sidebarOp.kind)}>
          <AnnotationOperationPanel progress={sidebarOp} compact />
        </div>
      )}

      <LibraryFooter
        init={app.init}
        onAbout={() => app.setCenterView("about")}
        theme={theme}
        onThemeChange={setTheme}
      />

      {ctx && (
        <SpaceContextMenu
          x={ctx.x}
          y={ctx.y}
          space={ctx.space}
          onClose={() => setCtx(null)}
          onOpen={() => {
            app.selectSpace(ctx.space.id);
            setCtx(null);
          }}
          onRename={() => {
            app.setInspector({ type: "space", spaceId: ctx.space.id });
            setCtx(null);
          }}
          onDelete={() => {
            void app.deleteSpace(ctx.space.id);
            setCtx(null);
          }}
        />
      )}
    </aside>
  );
}

function SidebarLink({
  icon,
  label,
  current,
  disabled,
  hint,
  onClick,
}: {
  icon: React.ReactNode;
  label: string;
  current?: boolean;
  disabled?: boolean;
  hint?: string;
  onClick?: () => void;
}) {
  return (
    <button
      type="button"
      className={`sidebar__nav-item ${disabled ? "sidebar__nav-item--disabled" : ""}`}
      aria-current={current ? "page" : undefined}
      aria-disabled={disabled}
      title={disabled ? hint : undefined}
      onClick={disabled ? undefined : onClick}
    >
      {icon}
      <span>{label}</span>
      {disabled && hint && (
        <span style={{ marginLeft: "auto", fontSize: 10, color: "var(--color-text-tertiary)" }}>
          Soon
        </span>
      )}
    </button>
  );
}