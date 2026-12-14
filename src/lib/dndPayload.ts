import { DND_MIME, DND_PAYLOAD_MIME, type VerseRef } from "../types";
import { parseVerseKey } from "../types";

export type DndPayload =
  | { kind: "verses"; refs: VerseRef[] }
  | { kind: "space_items"; itemIds: string[]; mode: "move" | "copy" }
  | { kind: "space"; spaceId: string };

export function writeDndPayload(dt: DataTransfer, payload: DndPayload, label: string) {
  dt.setData(DND_PAYLOAD_MIME, JSON.stringify(payload));
  if (payload.kind === "verses") {
    dt.setData(DND_MIME, JSON.stringify(payload.refs.map(verseRefKey)));
  }
  dt.effectAllowed = payload.kind === "space_items" && payload.mode === "copy" ? "copyMove" : "move";
  const ghost = document.createElement("div");
  ghost.className = "vf-drag-ghost";
  ghost.textContent = label;
  document.body.appendChild(ghost);
  dt.setDragImage(ghost, 12, 12);
  requestAnimationFrame(() => ghost.remove());
}

function verseRefKey(r: VerseRef): string {
  return `${r.edition_id}:${r.osis_id}:${r.chapter}:${r.verse}`;
}

export function readDndPayload(dt: DataTransfer): DndPayload | null {
  const raw = dt.getData(DND_PAYLOAD_MIME);
  if (raw) {
    try {
      return JSON.parse(raw) as DndPayload;
    } catch {
      return null;
    }
  }
  const legacy = dt.getData(DND_MIME);
  if (!legacy) return null;
  try {
    const keys = JSON.parse(legacy) as string[];
    const refs = keys.map(parseVerseKey).filter((r): r is VerseRef => r != null);
    return refs.length ? { kind: "verses", refs } : null;
  } catch {
    return null;
  }
}