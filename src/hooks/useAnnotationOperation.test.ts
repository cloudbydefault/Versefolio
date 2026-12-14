import { describe, expect, it } from "vitest";
import { operationKindLabel, operationPercent } from "./useAnnotationOperation";
import type { AnnotationOperationProgress } from "../types";

function sampleProgress(overrides: Partial<AnnotationOperationProgress> = {}): AnnotationOperationProgress {
  return {
    operationId: "op-1",
    kind: "validate",
    stage: "Reading source",
    processed: 50,
    total: 100,
    matched: 40,
    unmatched: 10,
    ambiguous: 0,
    elapsedMs: 1200,
    cancellable: true,
    done: false,
    success: false,
    error: null,
    validationDigest: null,
    ...overrides,
  };
}

describe("operationPercent", () => {
  it("returns rounded percent when total is known", () => {
    expect(operationPercent(sampleProgress())).toBe(50);
  });

  it("returns null when total is unknown", () => {
    expect(operationPercent(sampleProgress({ total: null }))).toBeNull();
  });
});

describe("operationKindLabel", () => {
  it("maps known kinds", () => {
    expect(operationKindLabel("replace")).toBe("Replace annotations");
    expect(operationKindLabel("unknown")).toBe("Annotation operation");
  });
});