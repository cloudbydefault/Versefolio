import { useCallback, useEffect, useState } from "react";
import { api } from "../../api/client";
import type { AppInitStatus, LibraryDiagnostics } from "../../types";
import type { AnnotationOperationApi } from "../../hooks/useAnnotationOperation";
import { LibraryAnnotationsPanel } from "./LibraryAnnotationsPanel";
import { WorkspaceBackupPanel } from "./WorkspaceBackupPanel";
import { ExportWorkspaceDialog } from "./ExportWorkspaceDialog";
import type { SpaceSummary } from "../../types";
import { Button } from "../ui";
import { useAppUpdater } from "../../hooks/useAppUpdater";

export function AboutPanel({
  init,
  annotationOp,
  onAnnotationsChanged,
  onPrepareWorkspaceRestore,
  onWorkspaceRestored,
  spaces,
}: {
  init: AppInitStatus | null;
  annotationOp: AnnotationOperationApi;
  spaces: SpaceSummary[];
  onAnnotationsChanged?: () => void;
  onPrepareWorkspaceRestore?: () => Promise<void>;
  onWorkspaceRestored?: () => Promise<void>;
}) {
  const [exportOpen, setExportOpen] = useState(false);
  const [diag, setDiag] = useState<LibraryDiagnostics | null>(null);
  const [diagLoading, setDiagLoading] = useState(false);
  const [diagError, setDiagError] = useState<string | null>(null);

  const updater = useAppUpdater({
    autoCheck: true,
    onRequireSaveFlush: onPrepareWorkspaceRestore,
  });

  const loadDiagnostics = useCallback(() => {
    setDiagLoading(true);
    setDiagError(null);
    void api
      .libraryDiagnostics()
      .then((d) => {
        setDiag(d);
      })
      .catch((e) => {
        setDiag(null);
        setDiagError(String(e));
      })
      .finally(() => setDiagLoading(false));
  }, []);

  useEffect(() => {
    loadDiagnostics();
  }, [init?.is_demo_fixture, init?.corpus_upgrade_message, loadDiagnostics]);

  useEffect(() => {
    const { progress } = annotationOp;
    if (progress?.done && progress.success && progress.kind !== "validate") {
      loadDiagnostics();
    }
  }, [annotationOp, loadDiagnostics]);

  if (!init) return null;
  return (
    <article className="about-panel">
      <h2>Library & diagnostics</h2>
      {init.demo_workspace && (
        <p className="vf-badge vf-badge--demo" style={{ display: "block", marginBottom: 12 }}>
          <strong>DEMO WORKSPACE</strong> — fictional Spaces and notes only. Personal Application
          Support data is not used while this mode is active.
        </p>
      )}
      {init.is_demo_fixture ? (
        <p>
          The active library is the <strong>demo fixture</strong> (development fallback). Install or
          bundle the full USFM import to work offline with the complete BSB and LSG 1910 text.
        </p>
      ) : (
        <p>
          <strong>Offline library active.</strong> Berean Standard Bible and Louis Segond 1910 are
          available locally without network access.
        </p>
      )}
      {init.corpus_upgrade_message && (
        <p style={{ color: "var(--color-text-secondary)" }}>{init.corpus_upgrade_message}</p>
      )}
      <div className="library-annotations__actions" style={{ marginBottom: 12 }}>
        <Button
          variant="ghost"
          size="sm"
          onClick={loadDiagnostics}
          disabled={diagLoading}
        >
          {diagLoading ? "Refreshing diagnostics…" : "Refresh diagnostics"}
        </Button>
      </div>
      {diagError && (
        <p className="library-annotations__message" role="alert">
          {diagError}
        </p>
      )}
      <dl>
        <dt>Application</dt>
        <dd>v{init.app_version}</dd>
        <dt>Build commit</dt>
        <dd style={{ fontFamily: "var(--font-mono, ui-monospace, monospace)", fontSize: 12 }}>
          {init.build_git_commit}
        </dd>
        <dt>Build time (UTC)</dt>
        <dd>{init.build_timestamp_utc}</dd>
        <dt>Frontend bundle</dt>
        <dd style={{ fontFamily: "var(--font-mono, ui-monospace, monospace)", fontSize: 12 }}>
          {init.frontend_main_sha256}
        </dd>
        <dt>UI marker</dt>
        <dd>{init.frontend_ui_marker}</dd>
        <dt>Workspace schema</dt>
        <dd>
          v{init.workspace_schema_version}
          {init.workspace_schema_version !== init.workspace_schema_target
            ? ` (app targets v${init.workspace_schema_target})`
            : null}
        </dd>
        <dt>Running executable</dt>
        <dd style={{ wordBreak: "break-all", fontSize: 12 }}>{init.executable_path}</dd>
        <dt>Corpus</dt>
        <dd>{init.corpus_label}</dd>
        <dt>Demo fixture</dt>
        <dd>{init.is_demo_fixture ? "Yes" : "No"}</dd>
        {diagLoading && !diag && (
          <>
            <dt>Library statistics</dt>
            <dd>Loading…</dd>
          </>
        )}
        {diag?.editions.map((e) => (
          <div key={e.edition_id} style={{ display: "contents" }}>
            <dt>{e.edition_id}</dt>
            <dd>
              {e.book_count} books · {e.chapter_count} chapters · {e.verse_count.toLocaleString()}{" "}
              verses
            </dd>
          </div>
        ))}
        {diag?.parser_version && (
          <>
            <dt>Importer</dt>
            <dd>{diag.parser_version}</dd>
          </>
        )}
        {diag?.content_fingerprint && (
          <>
            <dt>Active corpus fingerprint</dt>
            <dd style={{ fontFamily: "var(--font-mono, ui-monospace, monospace)", fontSize: 12 }}>
              {diag.content_fingerprint}
            </dd>
          </>
        )}
        {diag?.bundled_content_fingerprint && (
          <>
            <dt>Bundled corpus fingerprint</dt>
            <dd style={{ fontFamily: "var(--font-mono, ui-monospace, monospace)", fontSize: 12 }}>
              {diag.bundled_content_fingerprint}
            </dd>
          </>
        )}
        {diag && (
          <>
            <dt>Schema</dt>
            <dd>v{diag.scripture_schema_version}</dd>
            <dt>Hebrew tokens</dt>
            <dd>{diag.hebrew_token_count.toLocaleString()}</dd>
            <dt>Greek tokens</dt>
            <dd>{diag.greek_token_count.toLocaleString()}</dd>
            <dt>Greek Strong tokens</dt>
            <dd>{diag.greek_strong_annotated_tokens.toLocaleString()}</dd>
            <dt>Bundle match</dt>
            <dd>
              {diag.bundled_matches_installed
                ? "Active corpus matches bundled resource"
                : "Active corpus differs from bundled resource"}
            </dd>
          </>
        )}
        <dt>FTS5</dt>
        <dd>{init.fts5_available ? "Available (search index)" : "Unavailable"}</dd>
        <dt>Active corpus path</dt>
        <dd style={{ wordBreak: "break-all" }}>{diag?.active_corpus_path ?? init.scripture_path}</dd>
        <dt>Resource corpus path</dt>
        <dd style={{ wordBreak: "break-all" }}>
          {init.bundled_corpus_path ?? diag?.bundled_corpus_path ?? "—"}
        </dd>
        <dt>Workspace DB</dt>
        <dd style={{ wordBreak: "break-all" }}>{init.workspace_path}</dd>
        <dt>Reference DB</dt>
        <dd style={{ wordBreak: "break-all" }}>{init.reference_path}</dd>
      </dl>
      {diag?.source_zip_note && (
        <p style={{ marginTop: 16, fontSize: 12 }}>{diag.source_zip_note}</p>
      )}
      <section className="library-panel" style={{ marginTop: 24 }} aria-labelledby="app-updates-heading">
        <h3 id="app-updates-heading">Updates</h3>
        <p style={{ fontSize: 13, color: "var(--color-text-secondary)" }}>
          Checks the public GitHub pre-release channel in the background. Installing an update backs up
          your workspace first; unsaved note edits are flushed when possible.
        </p>
        {updater.message && (
          <p className="library-annotations__message" role="status">
            {updater.message}
          </p>
        )}
        {updater.phase === "downloading" && (
          <p role="status">Downloading… {updater.progress}%</p>
        )}
        {updater.update && updater.phase !== "downloading" && (
          <p style={{ fontSize: 13 }}>
            {updater.update.body?.slice(0, 280) ?? `Version ${updater.update.version} is ready.`}
          </p>
        )}
        <div className="library-annotations__actions" style={{ marginTop: 8 }}>
          <Button variant="ghost" size="sm" onClick={() => void updater.checkForUpdates(true)}>
            Check for updates
          </Button>
          {updater.update && (
            <Button
              variant="primary"
              size="sm"
              disabled={updater.phase === "downloading"}
              onClick={() => void updater.downloadAndInstall()}
            >
              Download and restart…
            </Button>
          )}
        </div>
      </section>
      <WorkspaceBackupPanel
        onPrepareRestore={onPrepareWorkspaceRestore}
        onRestored={onWorkspaceRestored}
      />
      <section className="library-panel" style={{ marginTop: 24 }} aria-labelledby="workspace-export-heading">
        <h3 id="workspace-export-heading">Markdown export</h3>
        <p style={{ fontSize: 13, color: "var(--color-text-secondary)" }}>
          Export personal Spaces, notes, captures, and highlights for Obsidian or plain Markdown tools.
        </p>
        <Button variant="primary" size="sm" style={{ marginTop: 8 }} onClick={() => setExportOpen(true)}>
          Export workspace…
        </Button>
      </section>
      <ExportWorkspaceDialog open={exportOpen} spaces={spaces} onClose={() => setExportOpen(false)} />
      <LibraryAnnotationsPanel
        isDemoFixture={init.is_demo_fixture}
        annotationOp={annotationOp}
        onImported={() => onAnnotationsChanged?.()}
      />
      <p style={{ marginTop: 24 }}>
        Versefolio application source: <strong>MIT License</strong> (Copyright cloudbydefault,
        2026). Bundled Scripture, lexicon, reference, and map data keep their own licenses — see{" "}
        <code>THIRD_PARTY_NOTICES.md</code>, <code>docs/DATA_LICENSING.md</code>, and{" "}
        <code>LICENSE</code> in the application resources.
      </p>
      <p style={{ marginTop: 12, fontSize: 13, color: "var(--color-text-secondary)" }}>
        macOS builds from this repository are adhoc-signed and not notarized.
      </p>
    </article>
  );
}