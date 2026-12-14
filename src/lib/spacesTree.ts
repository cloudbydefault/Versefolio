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