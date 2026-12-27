import type { LabelBox } from "./labels";

export type ScreenLabel = {
  id: string;
  text: string;
  sx: number;
  sy: number;
  priority: number;
  fontSize: number;
  className: string;
};

export function layoutScreenLabels(
  candidates: Omit<ScreenLabel, "sx" | "sy">[],
  positions: Map<string, { sx: number; sy: number }>,
  placed: LabelBox[],
  opts: { offsetX?: number; offsetY?: number; maxLabels?: number } = {},
): ScreenLabel[] {
  const ox = opts.offsetX ?? 6;
  const oy = opts.offsetY ?? -4;
  const sorted = [...candidates].sort((a, b) => b.priority - a.priority);
  const out: ScreenLabel[] = [];
  for (const c of sorted) {
    const pos = positions.get(c.id);
    if (!pos) continue;
    const w = c.text.length * (c.fontSize * 0.55);
    const h = c.fontSize + 4;
    const box: LabelBox = { x: pos.sx + ox, y: pos.sy + oy - h, w, h };
    if (placed.some((p) => boxesOverlap(box, p))) continue;
    placed.push(box);
    out.push({ ...c, sx: pos.sx + ox, sy: pos.sy + oy });
    if (out.length >= (opts.maxLabels ?? 24)) break;
  }
  return out;
}

function boxesOverlap(a: LabelBox, b: LabelBox): boolean {
  return a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;
}