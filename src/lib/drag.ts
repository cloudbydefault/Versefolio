import { DND_MIME } from "../types";

export function setVerseDragData(dataTransfer: DataTransfer, payload: string, count: number) {
  dataTransfer.setData(DND_MIME, payload);
  dataTransfer.effectAllowed = "copy";

  const ghost = document.createElement("div");
  ghost.className = "vf-drag-ghost";
  ghost.textContent = `${count} verse${count === 1 ? "" : "s"} selected`;
  document.body.appendChild(ghost);
  dataTransfer.setDragImage(ghost, 12, 12);
  requestAnimationFrame(() => ghost.remove());
}