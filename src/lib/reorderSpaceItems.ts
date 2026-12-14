/**
 * Insert dragged ids (in their current relative order) before `insertBeforeId`.
 * `null` insertBeforeId appends at end.
 */
export function reorderItemIds(
  currentOrder: string[],
  draggedIds: string[],
  insertBeforeId: string | null,
): string[] {
  const dragSet = new Set(draggedIds);
  const remaining = currentOrder.filter((id) => !dragSet.has(id));
  const block = currentOrder.filter((id) => dragSet.has(id));
  if (block.length === 0) return currentOrder;
  if (insertBeforeId === null) {
    return [...remaining, ...block];
  }
  const idx = remaining.indexOf(insertBeforeId);
  if (idx < 0) return currentOrder;
  return [...remaining.slice(0, idx), ...block, ...remaining.slice(idx)];
}

export function moveItemByDelta(order: string[], ids: string[], delta: number): string[] {
  const idSet = new Set(ids);
  const indices = order
    .map((id, i) => (idSet.has(id) ? i : -1))
    .filter((i) => i >= 0);
  if (indices.length === 0) return order;
  const min = Math.min(...indices);
  const max = Math.max(...indices);
  if (delta < 0 && min === 0) return order;
  if (delta > 0 && max === order.length - 1) return order;
  const next = [...order];
  const block = indices.map((i) => next[i]);
  for (const i of [...indices].reverse()) {
    next.splice(i, 1);
  }
  const insertAt = Math.max(0, Math.min(next.length, min + delta));
  next.splice(insertAt, 0, ...block);
  return next;
}