import { useEffect, useState } from "react";
import { api } from "../../api/client";
import type { AppInitStatus, LibraryDiagnostics } from "../../types";
import { LibraryAnnotationsPanel } from "./LibraryAnnotationsPanel";

export function AboutPanel({
  init,
  onAnnotationsChanged,
}: {
  init: AppInitStatus | null;
  onAnnotationsChanged?: () => void;
}) {
  const [diag, setDiag] = useState<LibraryDiagnostics | null>(null);
  useEffect(() => {
    void api.libraryDiagnostics().then(setDiag).catch(() => setDiag(null));
  }, [init?.is_demo_fixture]);

  if (!init) return null;
  return (
    <article className="about-panel">
      <h2>Library & diagnostics</h2>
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
      <dl>
        <dt>Corpus</dt>
        <dd>{init.corpus_label}</dd>
        <dt>Demo fixture</dt>
        <dd>{init.is_demo_fixture ? "Yes" : "No"}</dd>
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
            <dt>Corpus fingerprint</dt>
            <dd style={{ fontFamily: "var(--font-mono, ui-monospace, monospace)", fontSize: 12 }}>
              {diag.content_fingerprint.slice(0, 18)}…
            </dd>
          </>
        )}
        {diag && (
          <>
            <dt>Schema</dt>
            <dd>v{diag.scripture_schema_version}</dd>
            <dt>Greek Strong tokens</dt>
            <dd>{diag.greek_strong_annotated_tokens.toLocaleString()}</dd>
            <dt>Bundle match</dt>
            <dd>{diag.bundled_matches_installed ? "Installed matches app bundle" : "Differs from bundle"}</dd>
          </>
        )}
        <dt>FTS5</dt>
        <dd>{init.fts5_available ? "Available (search index)" : "Unavailable"}</dd>
        <dt>Scripture DB</dt>
        <dd style={{ wordBreak: "break-all" }}>{init.scripture_path}</dd>
        <dt>Workspace DB</dt>
        <dd style={{ wordBreak: "break-all" }}>{init.workspace_path}</dd>
      </dl>
      {diag?.source_zip_note && (
        <p style={{ marginTop: 16, fontSize: 12 }}>{diag.source_zip_note}</p>
      )}
      <LibraryAnnotationsPanel onImported={() => onAnnotationsChanged?.()} />
      <p style={{ marginTop: 24 }}>
        Source manifests, licenses, and USFM layout are documented in <code>docs/SOURCES.md</code>.
      </p>
    </article>
  );
}