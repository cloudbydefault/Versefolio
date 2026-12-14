import type { SpaceSummary } from "../types";

export interface SpaceTreeNode {
  space: SpaceSummary;
  children: SpaceTreeNode[];
}

export function buildSpaceTree(spaces: SpaceSummary[]): SpaceTreeNode[] {
  const byParent = new Map<string | null, SpaceSummary[]>();
  for (const s of spaces) {
    const pid = s.parent_id ?? null;
    const list = byParent.get(pid) ?? [];
    list.push(s);
    byParent.set(pid, list);
  }
  for (const list of byParent.values()) {
    list.sort((a, b) => (a.sort_order ?? 0) - (b.sort_order ?? 0) || a.name.localeCompare(b.name));
  }
  const walk = (parentId: string | null): SpaceTreeNode[] =>
    (byParent.get(parentId) ?? []).map((space) => ({
      space,
      children: walk(space.id),
    }));
  return walk(null);
}

/** True when `candidateId` is nested under `ancestorId` (not equal). */
export function isDescendantSpace(
  spaces: SpaceSummary[],
  ancestorId: string,
  candidateId: string,
): boolean {
  if (ancestorId === candidateId) return false;
  let current: string | null | undefined = candidateId;
  const seen = new Set<string>();
  while (current) {
    const row = spaces.find((s) => s.id === current);
    if (!row) break;
    if (row.parent_id === ancestorId) return true;
    const parent = row.parent_id ?? null;
    if (!parent || seen.has(parent)) break;
    seen.add(parent);
    current = parent;
  }
  return false;
}