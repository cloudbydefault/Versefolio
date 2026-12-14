import type { AnnotationOperationProgress } from "../../types";
import {
  operationKindLabel,
  operationPercent,
} from "../../hooks/useAnnotationOperation";
import { Button } from "../ui";

export function AnnotationOperationPanel({
  progress,
  compact = false,
  onCancel,
}: {
  progress: AnnotationOperationProgress;
  compact?: boolean;
  onCancel?: () => void;
}) {
  const pct = operationPercent(progress);
  const indeterminate = pct == null && !progress.done;

  return (
    <div
      className={`annotation-op${compact ? " annotation-op--compact" : ""}`}
      role="status"
      aria-live="polite"
      aria-busy={!progress.done}
    >
      <div className="annotation-op__header">
        <strong>{operationKindLabel(progress.kind)}</strong>
        {progress.done ? (
          <span
            className={
              progress.success ? "annotation-op__badge annotation-op__badge--ok" : "annotation-op__badge annotation-op__badge--err"
            }
          >
            {progress.success ? "Done" : "Failed"}
          </span>
        ) : progress.cancellable && onCancel ? (
          <Button variant="ghost" size="sm" onClick={onCancel}>
            Cancel
          </Button>
        ) : !progress.done ? (
          <span className="annotation-op__hint">Finalizing…</span>
        ) : null}
      </div>
      <p className="annotation-op__stage">{progress.stage}</p>
      {(pct != null || indeterminate) && !progress.done && (
        <progress
          className="annotation-op__bar"
          max={100}
          value={pct ?? undefined}
        >
          {pct != null ? `${pct}%` : "Working…"}
        </progress>
      )}
      {pct != null && !progress.done && (
        <p className="annotation-op__counts">
          {progress.processed.toLocaleString()} / {progress.total!.toLocaleString()} records ({pct}%)
        </p>
      )}
      {!compact && (progress.matched > 0 || progress.unmatched > 0) && (
        <p className="annotation-op__counts">
          Matched: {progress.matched.toLocaleString()} · Unmatched:{" "}
          {progress.unmatched.toLocaleString()}
          {progress.ambiguous > 0 && ` · Ambiguous: ${progress.ambiguous.toLocaleString()}`}
        </p>
      )}
      {!compact && progress.elapsedMs > 0 && (
        <p className="annotation-op__counts">
          Elapsed: {(progress.elapsedMs / 1000).toFixed(1)}s
        </p>
      )}
      {progress.error && <p className="annotation-op__error">{progress.error}</p>}
    </div>
  );
}