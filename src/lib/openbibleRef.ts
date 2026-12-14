/** OpenBible / Theographic scripture token (mirrors backend `parse_openbible_ref` subset). */
export type ParsedOpenBibleRef = {
  osisId: string;
  chapter: number;
  verse: number;
  verseEnd?: number;
};

const BOOK_MAP: Record<string, string> = {
  Gen: "Gen",
  Exod: "Exod",
  Ex: "Exod",
  Lev: "Lev",
  Num: "Num",
  Deut: "Deut",
  Josh: "Josh",
  Judg: "Judg",
  Ruth: "Ruth",
  "1Sam": "1Sam",
  "2Sam": "2Sam",
  "1Kgs": "1Kgs",
  "2Kgs": "2Kgs",
  "1Chr": "1Chr",
  "2Chr": "2Chr",
  Ezra: "Ezra",
  Neh: "Neh",
  Esth: "Esth",
  Job: "Job",
  Ps: "Ps",
  Prov: "Prov",
  Eccl: "Eccl",
  Song: "Song",
  Isa: "Isa",
  Jer: "Jer",
  Lam: "Lam",
  Ezek: "Ezek",
  Ezk: "Ezek",
  Dan: "Dan",
  Hos: "Hos",
  Joel: "Joel",
  Amos: "Amos",
  Obad: "Obad",
  Jonah: "Jonah",
  Mic: "Mic",
  Nah: "Nah",
  Hab: "Hab",
  Zeph: "Zeph",
  Hag: "Hag",
  Zech: "Zech",
  Mal: "Mal",
  Matt: "Matt",
  Mark: "Mark",
  Luke: "Luke",
  John: "John",
  Acts: "Acts",
  Rom: "Rom",
  "1Cor": "1Cor",
  "2Cor": "2Cor",
  Gal: "Gal",
  Eph: "Eph",
  Phil: "Phil",
  Col: "Col",
  "1Thess": "1Thess",
  "2Thess": "2Thess",
  "1Tim": "1Tim",
  "2Tim": "2Tim",
  Titus: "Titus",
  Phlm: "Phlm",
  Heb: "Heb",
  Jas: "Jas",
  "1Pet": "1Pet",
  "2Pet": "2Pet",
  "1John": "1John",
  "2John": "2John",
  "3John": "3John",
  Jude: "Jude",
  Rev: "Rev",
};

function parseSegment(seg: string): { osisId: string; chapter: number; verse: number } | null {
  const parts = seg.trim().split(".");
  if (parts.length < 3) return null;
  const book = parts[0]!;
  const osisId = BOOK_MAP[book];
  if (!osisId) return null;
  const chapter = Number(parts[1]);
  const verse = Number(parts[2]);
  if (!Number.isFinite(chapter) || !Number.isFinite(verse)) return null;
  return { osisId, chapter, verse };
}

export function parseOpenBibleRef(raw: string): ParsedOpenBibleRef | null {
  const text = raw.trim();
  if (!text) return null;
  const dash = text.indexOf("-");
  const left = dash >= 0 ? text.slice(0, dash) : text;
  const right = dash >= 0 ? text.slice(dash + 1) : undefined;
  const start = parseSegment(left);
  if (!start) return null;
  if (!right) return start;
  const end = parseSegment(right);
  if (!end || end.osisId !== start.osisId) return start;
  return { ...start, verseEnd: end.verse };
}

/** Extract OpenBible ref from Theographic markdown href `/gen#Gen.37.17` or raw `Gen.37.17`. */
export function scriptureRefFromTheographicHref(href: string): ParsedOpenBibleRef | null {
  const h = href.trim();
  const hash = h.includes("#") ? h.slice(h.indexOf("#") + 1) : h;
  const candidate = decodeURIComponent(hash).replace(/^\/+/, "");
  return parseOpenBibleRef(candidate);
}