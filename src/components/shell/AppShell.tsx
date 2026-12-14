import {
  Panel,
  PanelGroup,
  PanelResizeHandle,
  type ImperativePanelHandle,
} from "react-resizable-panels";
import { useEffect, useRef, useState } from "react";
import { useAnnotationOperation } from "../../hooks/useAnnotationOperation";
import { useResearchTabs } from "../../hooks/useResearchTabs";
import { useVersefolioApp } from "../../hooks/useVersefolioApp";
import { ResearchTabBar } from "./ResearchTabBar";
import { Button } from "../ui";
import { CenterWorkspace } from "./CenterWorkspace";
import { PassageCaptureDialog } from "../reader/PassageCaptureDialog";
import { CreateSubSpaceDialog } from "../spaces/CreateSubSpaceDialog";
import { EditPassageDialog } from "../spaces/EditPassageDialog";
import { MergePassagesDialog } from "../spaces/MergePassagesDialog";
import { CreateSpaceDialog } from "./CreateSpaceDialog";
import { Sidebar } from "./Sidebar";
import { StudyInspector } from "./StudyInspector";
import { ToastHost } from "./ToastHost";
import { PanelRightOpen } from "lucide-react";

export function AppShell() {
  const inspectorRef = useRef<ImperativePanelHandle>(null);
  const [inspectorCollapsed, setInspectorCollapsed] = useState(() => {
    return localStorage.getItem("vf-inspector-collapsed") === "1";
  });

  const expandInspector = () => {
    inspectorRef.current?.expand();
    setInspectorCollapsed(false);
    localStorage.setItem("vf-inspector-collapsed", "0");
  };

  const annotationOp = useAnnotationOperation();
  const app = useVersefolioApp({ onExpandInspector: expandInspector });
  const researchTabs = useResearchTabs(app);

  useEffect(() => {
    if (inspectorCollapsed) inspectorRef.current?.collapse();
  }, [inspectorCollapsed]);

  useEffect(() => {
    const onBeforeUnload = () => {
      void app.flushPendingNoteSave();
    };
    window.addEventListener("beforeunload", onBeforeUnload);
    return () => window.removeEventListener("beforeunload", onBeforeUnload);
  }, [app.flushPendingNoteSave]);

  const collapseInspector = () => {
    inspectorRef.current?.collapse();
    setInspectorCollapsed(true);
    localStorage.setItem("vf-inspector-collapsed", "1");
  };

  return (
    <div className="app-shell">
      {app.init?.demo_workspace && (
        <div className="vf-demo-banner" role="status">
          DEMO WORKSPACE — isolated app data at{" "}
          <code className="vf-demo-banner__path">{app.init.workspace_path}</code>
        </div>
      )}
      {app.error && (
        <div className="alert-inline" role="alert">
          <span>{app.error}</span>
          <Button variant="ghost" size="sm" onClick={() => app.setError(null)}>
            Dismiss
          </Button>
        </div>
      )}

      <PanelGroup
        direction="horizontal"
        className="app-main-panels"
        autoSaveId="versefolio-layout-v1"
      >
        <Panel defaultSize={18} minSize={15} maxSize={28}>
          <Sidebar
            app={app}
            annotationOp={annotationOp}
            onNavigate={(view) => void researchTabs.navigateCenter(view)}
            onOpenSpace={(spaceId) => void researchTabs.openSpaceTab(spaceId)}
          />
        </Panel>
        <PanelResizeHandle className="resize-handle" />
        <Panel minSize={42} defaultSize={58}>
          <div className="center-panel">
            <ResearchTabBar tabs={researchTabs} />
            <CenterWorkspace app={app} annotationOp={annotationOp} researchTabs={researchTabs} />
          </div>
        </Panel>
        <PanelResizeHandle className="resize-handle" />
        <Panel
          ref={inspectorRef}
          defaultSize={24}
          minSize={16}
          maxSize={36}
          collapsible
          collapsedSize={0}
          onCollapse={() => {
            setInspectorCollapsed(true);
            localStorage.setItem("vf-inspector-collapsed", "1");
          }}
          onExpand={() => {
            setInspectorCollapsed(false);
            localStorage.setItem("vf-inspector-collapsed", "0");
          }}
        >
          <StudyInspector app={app} researchTabs={researchTabs} onCollapse={collapseInspector} />
        </Panel>
      </PanelGroup>

      {inspectorCollapsed && (
        <Button
          variant="primary"
          size="icon"
          style={{ position: "fixed", right: 12, bottom: 72, zIndex: 50 }}
          aria-label="Show inspector"
          onClick={expandInspector}
        >
          <PanelRightOpen size={16} />
        </Button>
      )}

      <CreateSpaceDialog
        open={app.createSpaceOpen}
        captureAfterCreate={app.selectedRefs.length > 0}
        onClose={() => app.setCreateSpaceOpen(false)}
        onCreate={(name, capture) => void app.createSpace(name, capture)}
      />

      {app.passageCapturePrompt && (
        <PassageCaptureDialog
          spaceName={
            app.spaces.find((s) => s.id === app.passageCapturePrompt!.spaceId)?.name ?? "Space"
          }
          adding={app.passageCapturePrompt.verses}
          candidates={app.passageCapturePrompt.candidates}
          bookName={app.passageCapturePrompt.bookName}
          onClose={() => app.setPassageCapturePrompt(null)}
          onExtend={(itemId) =>
            app.confirmExtendPassage(
              itemId,
              app.passageCapturePrompt!.verses,
              app.passageCapturePrompt!.spaceId,
            )
          }
          onSeparate={() =>
            app.confirmSeparatePassage(
              app.passageCapturePrompt!.spaceId,
              app.passageCapturePrompt!.verses,
            )
          }
        />
      )}

      {app.addToExistingPrompt && (
        <PassageCaptureDialog
          spaceName={
            app.spaces.find((s) => s.id === app.addToExistingPrompt!.spaceId)?.name ?? "Space"
          }
          adding={app.addToExistingPrompt.verses}
          candidates={app.addToExistingPrompt.candidates}
          bookName={app.addToExistingPrompt.bookName}
          onClose={() => app.setAddToExistingPrompt(null)}
          onExtend={(itemId) =>
            app.confirmExtendPassage(
              itemId,
              app.addToExistingPrompt!.verses,
              app.addToExistingPrompt!.spaceId,
            )
          }
          onSeparate={() =>
            app.confirmSeparatePassage(
              app.addToExistingPrompt!.spaceId,
              app.addToExistingPrompt!.verses,
            )
          }
        />
      )}

      {app.mergePassagesPrompt && (
        <MergePassagesDialog
          items={app.mergePassagesPrompt}
          onClose={() => app.setMergePassagesPrompt(null)}
          onConfirm={(primaryId) => app.confirmMergePassages(primaryId)}
        />
      )}

      {app.editPassageState && (
        <EditPassageDialog
          item={app.editPassageState.item}
          chapterVerses={app.editPassageState.chapterVerses}
          pendingAdd={app.editPassageState.pendingAdd}
          bookName={app.editPassageState.item.verses[0]?.book_name}
          onClose={() => app.setEditPassageState(null)}
          onSave={(refs) => app.saveEditedPassage(refs)}
        />
      )}

      {app.createSubSpaceParent && (
        <CreateSubSpaceDialog
          parent={app.createSubSpaceParent}
          onClose={() => app.setCreateSubSpaceParent(null)}
          onCreate={(name, description) =>
            app.createChildSpace(app.createSubSpaceParent!.id, name, description)
          }
        />
      )}

      <ToastHost
        toast={app.toast}
        onDismiss={() => app.setToast(null)}
        onRefresh={app.refreshSpaces}
      />
    </div>
  );
}