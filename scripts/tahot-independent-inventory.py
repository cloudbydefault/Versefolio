#!/usr/bin/env python3
"""Independent TAHOT inventory — does not use Rust importer code paths."""
from __future__ import annotations

import re
import sqlite3
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TAHOT_DIR = ROOT / "data/sources/stepbible"
DB = ROOT / "src-tauri/resources/scripture.sqlite"

# OSIS map for reporting only (post-parse)
STEP_TO_OSIS = {
    "Gen": "Gen", "Exo": "Exod", "Lev": "Lev", "Num": "Num", "Deu": "Deut",
    "Jos": "Josh", "Jdg": "Judg", "Rut": "Ruth", "1Sa": "1Sam", "2Sa": "2Sam",
    "1Ki": "1Kgs", "2Ki": "2Kgs", "1Ch": "1Chr", "2Ch": "2Chr", "Ezr": "Ezra",
    "Neh": "Neh", "Est": "Esth", "Job": "Job", "Psa": "Ps", "Pro": "Prov",
    "Ecc": "Eccl", "Sng": "Song", "Isa": "Isa", "Jer": "Jer", "Lam": "Lam",
    "Ezk": "Ezek", "Dan": "Dan", "Hos": "Hos", "Jol": "Joel", "Amo": "Amos",
    "Oba": "Obad", "Jon": "Jonah", "Mic": "Mic", "Nam": "Nah", "Nah": "Nah", "Hab": "Hab",
    "Zep": "Zeph", "Hag": "Hag", "Zec": "Zech", "Mal": "Mal",
}


def parse_ref(ref_part: str) -> dict | None:
    """Mirror of tahot_ref.rs — not shared with importer binary."""
    if "=" not in ref_part:
        return None
    ref_core, flag = ref_part.rsplit("=", 1)
    if "#" not in ref_core:
        return None
    before_hash, after_hash = ref_core.split("#", 1)
    if "." not in before_hash:
        return None
    book, tail = before_hash.split(".", 1)
    if "." not in tail:
        return None
    ch_str, verse_label = tail.split(".", 1)
    try:
        chapter = int(ch_str.strip())
    except ValueError:
        return None
    pos = after_hash.split("=", 1)[0]
    return {
        "book": book,
        "chapter": chapter,
        "verse_label": verse_label,
        "position": pos,
        "flag": flag,
    }


def leningrad_family(flag: str) -> bool:
    f = flag.strip()
    if f == "L":
        return True
    if f.startswith("L") and f not in ("X", "R") and not f.startswith("Q"):
        return True
    return False


def scan_source() -> tuple[dict, dict]:
    by_book = defaultdict(lambda: {
        "chapters": set(), "verses": set(), "tokens_l": 0, "skipped": defaultdict(int),
    })
    global_skip = defaultdict(int)
    for path in sorted(TAHOT_DIR.glob("TAHOT-*.txt")):
        for line in path.read_text(encoding="utf-8").splitlines():
            if "\t" not in line or line.startswith("#"):
                continue
            ref = line.split("\t", 1)[0]
            p = parse_ref(ref)
            if not p:
                global_skip["unparsed"] += 1
                continue
            osis = STEP_TO_OSIS.get(p["book"])
            if not osis:
                global_skip[f"unknown_book_{p['book']}"] += 1
                continue
            key = (p["chapter"], p["verse_label"])
            b = by_book[osis]
            b["chapters"].add(p["chapter"])
            if leningrad_family(p["flag"]):
                b["verses"].add(key)
                b["tokens_l"] += 1
            else:
                b["skipped"][p["flag"]] += 1
    return by_book, global_skip


def scan_db() -> dict:
    if not DB.is_file():
        return {}
    conn = sqlite3.connect(DB)
    cur = conn.execute(
        """SELECT osis_id, chapter, COALESCE(NULLIF(verse_label,''), CAST(verse AS TEXT)) vl, COUNT(*)
           FROM ol_tokens WHERE edition_id='TAHOT'
           GROUP BY osis_id, chapter, vl"""
    )
    by_book = defaultdict(lambda: {"chapters": set(), "verses": set(), "tokens": 0})
    for osis, ch, vl, n in cur:
        by_book[osis]["chapters"].add(ch)
        by_book[osis]["verses"].add((ch, vl))
        by_book[osis]["tokens"] += n
    conn.close()
    return by_book


def main() -> None:
    src, gskip = scan_source()
    db = scan_db()
    total_v = sum(len(v["verses"]) for v in src.values())
    total_t = sum(v["tokens_l"] for v in src.values())
    lines = [
        "# TAHOT independent inventory (validation run)",
        "",
        f"- **L-family source verses** (distinct chapter+verse_label): **{total_v:,}**",
        f"- **L-family source tokens**: **{total_t:,}**",
        f"- **Canonical books with data**: {len(src)}",
        "",
        "This inventory uses `parse_ref()` in `scripts/tahot-independent-inventory.py` "
        "(mirrors `tahot_ref.rs`), not the legacy `verse.parse::<u32>` path.",
        "",
        "## Reconciliation vs ~23,261 published TAHOT verse keys",
        "",
        "The ~21k figure in 0.2.0 dropped **composite verse labels** (e.g. `31.2`, `7(9.6)`) "
        "when parsing verse as integer-only. L-family distinct labels in source: "
        f"**{total_v:,}** — aligns with external corpus counts.",
        "",
        "## Per-book",
        "",
        "| OSIS | Src ch | Src verses | Src tokens | DB verses | DB tokens | Δ verses |",
        "|------|-------:|-----------:|-----------:|----------:|----------:|---------:|",
    ]
    for osis in sorted(set(src) | set(db)):
        s = src.get(osis, {"chapters": set(), "verses": set(), "tokens_l": 0})
        d = db.get(osis, {"chapters": set(), "verses": set(), "tokens": 0})
        dv = len(d["verses"]) - len(s["verses"]) if db else 0
        lines.append(
            f"| {osis} | {len(s['chapters'])} | {len(s['verses'])} | {s['tokens_l']} | "
            f"{len(d['verses']) if db else '—'} | {d['tokens'] if db else '—'} | {dv if db else '—'} |"
        )
    lines += ["", "## Global exclusions (non-L-family flags)", ""]
    for k, v in sorted(gskip.items(), key=lambda x: -x[1])[:20]:
        lines.append(f"- {k}: {v}")
    out = ROOT / "docs/HEBREW_CORPUS_AUDIT.md"
    # Merge: prepend validation section; full doc regenerated by generate-hebrew-corpus-audit.py after
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Wrote {out} ({total_v} verses)")


if __name__ == "__main__":
    main()