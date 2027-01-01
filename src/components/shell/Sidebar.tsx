import {
  BookOpen,
  Brain,
  ChevronDown,
  ChevronRight,
  FolderKanban,
  Plus,
  Search,
  Tags,
  ScrollText,
  Compass,
  HandHeart,
} from "lucide-react";
import { useRef, useState } from "react";
import { ItemContextMenu } from "../spaces/ItemContextMenu";
import { DeleteSpaceDialog } from "../spaces/DeleteSpaceDialog";
import { useTheme } from "../../hooks/useTheme";
import type { useVersefolioApp } from "../../hooks/useVersefolioApp";
import type { CenterView, SpaceSummary } from "../../types";
import { Button } from "../ui";
import type { AnnotationOperationApi } from "../../hooks/useAnnotationOperation";
import { operationKindLabel } from "../../hooks/useAnnotationOperation";
import { AnnotationOperationPanel } from "./AnnotationOperationPanel";
import { LibraryFooter } from "./LibraryFooter";
import { SpacesTree } from "../spaces/SpacesTree";
import { SpaceContextMenu } from "./SpaceContextMenu";

type App = ReturnType<typeof useVersefolioApp>;

export function Sidebar({
  app,
  annotationOp,
  onNavigate,
  onOpenSpace,
}: {
  app: App;
  annotationOp: AnnotationOperationApi;
  onNavigate: (view: CenterView) => void;
  onOpenSpace: (spaceId: string) => void;
}) {
  const { progress, running } = annotationOp;
  const sidebarOp =
    running && progress && app.centerView !== "about" ? progress : null;
  const { theme, setTheme } = useTheme();
  const [spacesOpen, setSpacesOpen] = useState(true);
  const [ctx, setCtx] = useState<{ space: SpaceSummary; x: number; y: number } | null>(
    null,
  );
  const scrollRef = useRef<HTMLDivElement>(null);

  return (
    <aside className="sidebar">
      <div className="sidebar__drag" data-tauri-drag-region />
      <div className="sidebar__brand" data-tauri-drag-region>
        <ScrollText size={16} strokeWidth={1.75} aria-hidden />
        Versefolio
      </div>

      <div className="sidebar__scroll" ref={scrollRef}>
        <nav className="sidebar__section" aria-label="Primary">
          <SidebarLink
            icon={<Search size={16} />}
            label="Search"
            current={app.centerView === "search"}
            onClick={() => onNavigate("search")}
          />
          <SidebarLink
            icon={<BookOpen size={16} />}
            label="Scripture"
            current={app.centerView === "scripture"}
            onClick={() => onNavigate("scripture")}
          />
          <SidebarLink
            icon={<BookOpen size={16} />}
            label="Lexicon"
            current={app.centerView === "lexicon"}
            onClick={() => onNavigate("lexicon")}
          />
          <SidebarLink
            icon={<Brain size={16} />}
            label="My Knowledge"
            current={app.centerView === "knowledge"}
            onClick={() => onNavigate("knowledge")}
          />
          <SidebarLink
            icon={<HandHeart size={16} />}
            label="Prayer Journal"
            current={app.centerView === "prayer"}
            onClick={() => onNavigate("prayer")}
          />
          <SidebarLink
            icon={<Compass size={16} />}
            label="Bible Explorer"
            current={app.centerView === "explorer" || app.centerView === "person" || app.centerView === "place" || app.centerView === "event" || app.centerView === "map"}
            onClick={() => onNavigate("explorer")}
          />
          <SidebarLink
            icon={<Tags size={16} />}
            label="All tags"
            current={app.centerView === "tags"}
            onClick={() => onNavigate("tags")}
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
              <SpacesTree app={app} scrollRef={scrollRef} onOpenSpace={onOpenSpace} />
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
        onAbout={() => onNavigate("about")}
        theme={theme}
        onThemeChange={setTheme}
      />

      {(ctx || app.spaceContextMenu) && (
        <SpaceContextMenu
          x={(ctx ?? app.spaceContextMenu)!.x}
          y={(ctx ?? app.spaceContextMenu)!.y}
          space={(ctx ?? app.spaceContextMenu)!.space}
          onClose={() => {
            setCtx(null);
            app.setSpaceContextMenu(null);
          }}
          onOpen={() => {
            const s = (ctx ?? app.spaceContextMenu)!.space;
            void onOpenSpace(s.id);
            setCtx(null);
            app.setSpaceContextMenu(null);
          }}
          onRename={() => {
            const s = (ctx ?? app.spaceContextMenu)!.space;
            app.setInspector({ type: "space", spaceId: s.id });
            setCtx(null);
            app.setSpaceContextMenu(null);
          }}
          onAddChild={() => {
            const s = (ctx ?? app.spaceContextMenu)!.space;
            app.openCreateSubSpace(s);
            setCtx(null);
            app.setSpaceContextMenu(null);
          }}
          onDelete={() => {
            const s = (ctx ?? app.spaceContextMenu)!.space;
            app.requestDeleteSpace(s);
            setCtx(null);
            app.setSpaceContextMenu(null);
          }}
        />
      )}

      {app.pendingDeleteSpace && (
        <DeleteSpaceDialog
          space={app.pendingDeleteSpace}
          spaces={app.spaces}
          onClose={() => app.setPendingDeleteSpace(null)}
          onConfirm={(strategy, moveItemsTo) =>
            app.deleteSpaceWithStrategy(app.pendingDeleteSpace!.id, strategy, moveItemsTo)
          }
        />
      )}

      {app.itemContextMenu && (
        <ItemContextMenu
          x={app.itemContextMenu.x}
          y={app.itemContextMenu.y}
          item={app.itemContextMenu.item}
          onClose={() => app.setItemContextMenu(null)}
          onMoveUp={() => {
            void app.moveItemsByDelta([app.itemContextMenu!.item.id], -1);
            app.setItemContextMenu(null);
          }}
          onMoveDown={() => {
            void app.moveItemsByDelta([app.itemContextMenu!.item.id], 1);
            app.setItemContextMenu(null);
          }}
          onRemove={() => {
            void app.removeItem(app.itemContextMenu!.item.id);
            app.setItemContextMenu(null);
          }}
          onEditPassage={
            app.itemContextMenu.item.item_kind === "passage"
              ? () => {
                  app.openEditPassage(app.itemContextMenu!.item);
                  app.setItemContextMenu(null);
                }
              : undefined
          }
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