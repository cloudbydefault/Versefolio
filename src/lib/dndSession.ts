import type { DndPayload } from "./dndPayload";

export type DragKind = "verses" | "space_items" | "space" | null;

export function classifyPayload(payload: DndPayload | null): DragKind {
  if (!payload) return null;
  return payload.kind;
}

export function dropTargetValid(
  payload: DndPayload | null,
  target:
    | { type: "space"; spaceId: string }
    | { type: "reorder"; spaceId: string },
  opts: {
    activeSpaceId: string | null;
    isDescendantSpace: (ancestorId: string, maybeDescendantId: string) => boolean;
  },
): boolean {
  if (!payload) return false;
  if (payload.kind === "verses") return true;
  if (payload.kind === "space_items") {
    if (target.type === "reorder") return target.spaceId === opts.activeSpaceId;
    return true;
  }
  if (payload.kind === "space") {
    if (target.type !== "space") return false;
    if (payload.spaceId === target.spaceId) return false;
    return !opts.isDescendantSpace(payload.spaceId, target.spaceId);
  }
  return false;
}