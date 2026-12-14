export type VfLinkTarget =
  | { kind: "space"; spaceId: string }
  | { kind: "item"; itemId: string }
  | { kind: "person"; entityId: string }
  | { kind: "place"; entityId: string }
  | { kind: "event"; entityId: string }
  | { kind: "scripture"; editionId: string; osisId: string; chapter: number; verse: number }
  | { kind: "highlight"; docKey: string }
  | { kind: "doc"; docKey: string };

/** Parse `vf:` research links from note markdown. */
export function parseVfUri(raw: string): VfLinkTarget | null {
  const uri = raw.startsWith("vf:") ? raw.slice(3) : raw;
  if (!uri) return null;

  const slash = uri.indexOf("/");
  const head = slash >= 0 ? uri.slice(0, slash) : uri;
  const rest = slash >= 0 ? uri.slice(slash + 1) : "";

  switch (head) {
    case "space":
      return rest ? { kind: "space", spaceId: rest } : null;
    case "item":
      return rest ? { kind: "item", itemId: rest } : null;
    case "person":
      return rest ? { kind: "person", entityId: rest } : null;
    case "place":
      return rest ? { kind: "place", entityId: rest } : null;
    case "event":
      return rest ? { kind: "event", entityId: rest } : null;
    case "highlight":
      return { kind: "highlight", docKey: rest || uri };
    case "scripture": {
      const parts = rest.split("/");
      if (parts.length < 4) return null;
      const chapter = Number(parts[2]);
      const verse = Number(parts[3]);
      if (!Number.isFinite(chapter) || !Number.isFinite(verse)) return null;
      return {
        kind: "scripture",
        editionId: parts[0],
        osisId: parts[1],
        chapter,
        verse,
      };
    }
    default:
      if (uri.startsWith("item:")) {
        return { kind: "item", itemId: uri.slice(5) };
      }
      if (uri.startsWith("highlight:")) {
        return { kind: "highlight", docKey: uri };
      }
      return { kind: "doc", docKey: uri };
  }
}

export function vfUriForEntity(kind: "person" | "place" | "event", entityId: string): string {
  return `vf:${kind}/${entityId}`;
}