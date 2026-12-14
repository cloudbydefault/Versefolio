import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { api } from "../api/client";
import type { AnnotationOperationProgress } from "../types";

const PROGRESS_EVENT = "annotation-operation-progress";

export function operationKindLabel(kind: string): string {
  switch (kind) {
    case "validate":
      return "Validate annotations";
    case "replace":
      return "Replace annotations";
    case "remove":
      return "Remove annotations";
    default:
      return "Annotation operation";
  }
}

export function operationPercent(progress: AnnotationOperationProgress): number | null {
  if (progress.total == null || progress.total === 0) {
    return null;
  }
  return Math.min(100, Math.round((progress.processed / progress.total) * 100));
}

export function useAnnotationOperation() {
  const [progress, setProgress] = useState<AnnotationOperationProgress | null>(null);

  const refreshStatus = useCallback(async () => {
    const snap = await api.annotationOperationStatus();
    setProgress(snap);
  }, []);

  useEffect(() => {
    void refreshStatus();
    let unlisten: (() => void) | undefined;
    void listen<AnnotationOperationProgress>(PROGRESS_EVENT, (event) => {
      setProgress(event.payload);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, [refreshStatus]);

  const running = Boolean(progress && !progress.done);

  const startValidate = useCallback(async (editionId: string, path: string) => {
    await api.annotationOperationValidate(editionId, path);
    await refreshStatus();
  }, [refreshStatus]);

  const startReplace = useCallback(async (editionId: string, path: string) => {
    await api.annotationOperationReplace(editionId, path);
    await refreshStatus();
  }, [refreshStatus]);

  const startRemove = useCallback(async (editionId: string) => {
    await api.annotationOperationRemove(editionId);
    await refreshStatus();
  }, [refreshStatus]);

  const cancel = useCallback(async () => {
    await api.annotationOperationCancel();
    await refreshStatus();
  }, [refreshStatus]);

  const fetchLastValidation = useCallback(async () => {
    return api.annotationOperationLastValidation();
  }, []);

  return {
    progress,
    running,
    startValidate,
    startReplace,
    startRemove,
    cancel,
    fetchLastValidation,
    refreshStatus,
  };
}

export type AnnotationOperationApi = ReturnType<typeof useAnnotationOperation>;