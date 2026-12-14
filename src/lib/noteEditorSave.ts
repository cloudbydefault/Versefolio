import type { SpaceItemDetail } from "../types";

export function noteContentSnapshot(item: Pick<SpaceItemDetail, "title" | "body_markdown">) {
  return {
    title: item.title ?? "Untitled",
    body: item.body_markdown ?? "",
  };
}

export function noteSnapshotsEqual(
  a: { title: string; body: string },
  b: { title: string; body: string },
) {
  return a.title === b.title && a.body === b.body;
}

export function shouldSkipNoteSave(
  current: { title: string; body: string },
  saved: { title: string; body: string },
) {
  return noteSnapshotsEqual(current, saved);
}