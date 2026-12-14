import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useState } from "react";
import { api } from "../../api/client";
import type { AnnotationOperationApi } from "../../hooks/useAnnotationOperation";
import type {
  TranslationAnnotationEditionStatus,
  TranslationAnnotationValidation,
} from "../../types";
import { AnnotationOperationPanel } from "./AnnotationOperationPanel";
import { Button } from "../ui";

const LSG_EDITION = "LSG1910";

export function LibraryAnnotationsPanel({
  isDemoFixture,
  onImported,
  annotationOp,
}: {
  isDemoFixture: boolean;
  onImported: () => void;
  annotationOp: AnnotationOperationApi;
}) {
  const [status, setStatus] = useState<TranslationAnnotationEditionStatus | null>(null);
  const [path, setPath] = useState("");
  const [validation, setValidation] = useState<TranslationAnnotationValidation | null>(null);
  const [permission, setPermission] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const { progress, running } = annotationOp;

  const refreshStatus = useCallback(() => {
    void api
      .translationAnnotationsStatus(LSG_EDITION)
      .then(setStatus)
      .catch(() => setStatus(null));
  }, []);

  useEffect(() => {
    refreshStatus();
  }, [refreshStatus]);

  useEffect(() => {
    if (!progress?.done) {
      return;
    }
    if (progress.kind === "validate") {
      if (progress.success) {
        void annotationOp.fetchLastValidation().then((v) => {
          setValidation(v);
          if (v && !v.valid) {
            setMessage("Validation failed — see errors below.");
          } else if (v?.valid) {
            setMessage("Validation complete. Confirm replacement when ready.");
          }
        });
      } else if (progress.error) {
        setMessage(progress.error);
        setValidation(null);
      }
    }
    if (progress.kind === "replace" && progress.success) {
      setMessage(
        `Activated ${progress.processed.toLocaleString()} reader-usable annotated words for LSG 1910.`,
      );
      setValidation(null);
      setPermission(false);
      refreshStatus();
      onImported();
    }
    if (progress.kind === "remove" && progress.success) {
      setMessage(`Removed local annotation rows. Scripture text unchanged.`);
      refreshStatus();
      onImported();
    }
  }, [progress, annotationOp, onImported, refreshStatus]);

  const pickFile = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "JSONL", extensions: ["jsonl"] }],
    });
    if (typeof selected === "string") {
      setPath(selected);
      setValidation(null);
      setMessage(null);
    }
  };

  const runValidate = async () => {
    if (!path.trim()) {
      setMessage("Choose a JSONL file first.");
      return;
    }
    setMessage(null);
    setValidation(null);
    try {
      await annotationOp.startValidate(LSG_EDITION, path);
    } catch (e) {
      setMessage(String(e));
    }
  };

  const runReplace = async () => {
    if (!permission) {
      setMessage("Confirm you may use this dataset locally before replacing annotations.");
      return;
    }
    if (!validation?.valid) {
      setMessage("Validate a supported JSONL file before replacing annotations.");
      return;
    }
    setMessage(null);
    try {
      await annotationOp.startReplace(LSG_EDITION, path);
    } catch (e) {
      setMessage(String(e));
    }
  };

  const runRemove = async () => {
    if (!status?.annotation_count) return;
    setMessage(null);
    try {
      await annotationOp.startRemove(LSG_EDITION);
    } catch (e) {
      setMessage(String(e));
    }
  };

  const activeProgress = progress && !progress.done ? progress : null;
  const failedProgress =
    progress?.done && !progress.success && progress.error ? progress : null;

  return (
    <section className="library-annotations" aria-labelledby="library-annotations-heading">
      <h3 id="library-annotations-heading">Annotated translation (local)</h3>
      {running && (
        <p className="library-annotations__message">
          An annotation operation is running. Scripture reading stays available; avoid starting a
          second validation or replacement until it finishes.
        </p>
      )}
      {isDemoFixture && (
        <p className="library-annotations__message">
          The demo fixture corpus is active. Install the complete offline library before validating
          or importing LSG annotations.
        </p>
      )}
      <p>
        Louis Segond 1910 <strong>word-level Strong annotations</strong> are not part of the default
        offline bundle. You may import a supported JSONL export for{" "}
        <strong>personal study on this Mac</strong> only. Redistribution or sharing the derived database
        remains your responsibility — Versefolio does not verify third-party licensing.
      </p>
      {status && status.annotation_count > 0 && (
        <p className="library-annotations__status">
          Reader-usable spans:{" "}
          <strong>{(status.reader_usable_words ?? status.annotation_count).toLocaleString()}</strong>{" "}
          clickable words across{" "}
          <strong>{status.annotated_verse_count.toLocaleString()}</strong> verse labels.
          {status.source_annotation_records != null && (
            <>
              {" "}
              (Source JSONL records:{" "}
              <strong>{status.source_annotation_records.toLocaleString()}</strong>.)
            </>
          )}
        </p>
      )}
      {activeProgress && (
        <AnnotationOperationPanel
          progress={activeProgress}
          onCancel={
            activeProgress.cancellable ? () => void annotationOp.cancel() : undefined
          }
        />
      )}
      <div className="library-annotations__actions">
        <Button variant="default" size="sm" onClick={() => void pickFile()} disabled={running}>
          Choose JSONL…
        </Button>
        <Button
          variant="default"
          size="sm"
          onClick={() => void runValidate()}
          disabled={running || !path}
        >
          Validate
        </Button>
        <Button
          variant="primary"
          size="sm"
          onClick={() => void runReplace()}
          disabled={running || isDemoFixture || !validation?.valid || !permission}
        >
          {status && status.annotation_count > 0 ? "Replace annotations" : "Import annotations"}
        </Button>
        {status && status.annotation_count > 0 && (
          <Button variant="ghost" size="sm" onClick={() => void runRemove()} disabled={running}>
            Remove local annotations
          </Button>
        )}
      </div>
      {path && (
        <p className="library-annotations__path" title={path}>
          {path}
        </p>
      )}
      <label className="library-annotations__ack">
        <input
          type="checkbox"
          checked={permission}
          onChange={(e) => setPermission(e.target.checked)}
          disabled={running}
        />
        I confirm I have permission to use this annotation dataset on this device for personal research,
        and I understand it is not redistributed with Versefolio releases.
      </label>
      {validation && (
        <dl className="library-annotations__report">
          <dt>Ready to replace</dt>
          <dd>{validation.valid ? "Yes" : "No"}</dd>
          <dt>Edition</dt>
          <dd>{validation.edition_id}</dd>
          <dt>Lines parsed</dt>
          <dd>{validation.lines_ok}</dd>
          <dt>Annotated words (JSONL)</dt>
          <dd>{validation.annotated_word_count.toLocaleString()}</dd>
          <dt>Annotated verses (JSONL)</dt>
          <dd>{validation.annotated_verse_count.toLocaleString()}</dd>
          {validation.lines_skipped_edition > 0 && (
            <>
              <dt>Skipped (other edition)</dt>
              <dd>{validation.lines_skipped_edition}</dd>
            </>
          )}
          {validation.corpus_check && (
            <>
              <dt>Corpus compatible</dt>
              <dd>{validation.corpus_check.compatible ? "Yes" : "No"}</dd>
              <dt>Source annotation records</dt>
              <dd>{validation.corpus_check.source_annotation_records.toLocaleString()}</dd>
              <dt>Matched verses</dt>
              <dd>{validation.corpus_check.matched_verses.toLocaleString()}</dd>
              <dt>Unmatched verses</dt>
              <dd>{validation.corpus_check.unmatched_verses.toLocaleString()}</dd>
              <dt>Reader-matched words</dt>
              <dd>{validation.corpus_check.matched_words.toLocaleString()}</dd>
              <dt>Unmatched words</dt>
              <dd>{validation.corpus_check.unmatched_words.toLocaleString()}</dd>
              <dt>Ambiguous merges</dt>
              <dd>{validation.corpus_check.ambiguous_words.toLocaleString()}</dd>
            </>
          )}
        </dl>
      )}
      {validation?.corpus_check?.errors && validation.corpus_check.errors.length > 0 && (
        <ul className="library-annotations__errors">
          {validation.corpus_check.errors.map((e) => (
            <li key={e}>{e}</li>
          ))}
        </ul>
      )}
      {validation && validation.errors.length > 0 && (
        <ul className="library-annotations__errors">
          {validation.errors.map((e) => (
            <li key={e}>{e}</li>
          ))}
        </ul>
      )}
      {message && <p className="library-annotations__message">{message}</p>}
      {failedProgress && <AnnotationOperationPanel progress={failedProgress} />}
      <p className="library-annotations__hint">
        Generate JSONL locally with <code>npm run extract:lsg-strong</code> (see{" "}
        <code>docs/LSG_STRONGS_ANNOTATIONS.md</code>). Scripture <code>display_text</code> stays
        unchanged; annotations live in a separate table.
      </p>
    </section>
  );
}