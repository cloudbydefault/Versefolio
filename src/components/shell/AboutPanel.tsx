import type { AppInitStatus } from "../../types";

export function AboutPanel({ init }: { init: AppInitStatus | null }) {
  if (!init) return null;
  return (
    <article className="about-panel">
      <h2>Library information</h2>
      <p>
        Versefolio is running on the <strong>milestone 0.1A demo fixture</strong>. This is{" "}
        <strong>not</strong> a complete Bible and must not be treated as full corpus coverage.
      </p>
      <dl>
        <dt>Corpus</dt>
        <dd>{init.corpus_label}</dd>
        <dt>Demo fixture</dt>
        <dd>{init.is_demo_fixture ? "Yes" : "No"}</dd>
        <dt>FTS5</dt>
        <dd>{init.fts5_available ? "Available" : "Unavailable"}</dd>
        <dt>Scripture DB</dt>
        <dd style={{ wordBreak: "break-all" }}>{init.scripture_path}</dd>
        <dt>Workspace DB</dt>
        <dd style={{ wordBreak: "break-all" }}>{init.workspace_path}</dd>
      </dl>
      <p style={{ marginTop: 24 }}>
        Downloaded USFM sources for Berean Standard Bible and Louis Segond 1910 are documented in{" "}
        <code>docs/SOURCES.md</code> and prepared for import in milestone <strong>0.1B</strong>.
      </p>
    </article>
  );
}