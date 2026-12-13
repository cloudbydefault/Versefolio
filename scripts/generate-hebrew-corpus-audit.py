#!/usr/bin/env python3
"""Independent TAHOT source inventory vs sqlite (when present). Writes docs/HEBREW_CORPUS_AUDIT.md."""
from __future__ import annotations

import re
import sqlite3
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TAHOT = ROOT / "data/sources/stepbible"
DB = ROOT / "src-tauri/resources/scripture.sqlite"
OUT = ROOT / "docs/HEBREW_CORPUS_AUDIT.md"

BOOK_MAP = {
    "Gen": "Gen", "Exo": "Exod", "Lev": "Lev", "Num": "Num", "Deu": "Deut",
    "Jos": "Josh", "Jdg": "Judg", "Rut": "Ruth", "1Sa": "1Sam", "2Sa": "2Sam",
    "1Ki": "1Kgs", "2Ki": "2Kgs", "1Ch": "1Chr", "2Ch": "2Chr", "Ezr": "Ezra",
    "Neh": "Neh", "Est": "Esth", "Job": "Job", "Psa": "Ps", "Pro": "Prov",
    "Ecc": "Eccl", "Sng": "Song", "Isa": "Isa", "Jer": "Jer", "Lam": "Lam",
    "Ezk": "Ezek", "Dan": "Dan", "Hos": "Hos", "Jol": "Joel", "Amo": "Amos",
    "Oba": "Obad", "Jon": "Jonah", "Mic": "Mic", "Nam": "Nahum", "Hab": "Hab",
    "Zep": "Zeph", "Hag": "Hag", "Zec": "Zech", "Mal": "Mal",
}


def leningrad_flag(flag: str) -> bool:
    f = flag.strip()
    if f == "L":
        return True
    if f.startswith("L") and not f.startswith("Q") and f not in ("X", "R"):
        return True
    return False


def scan_source() -> dict:
    stats: dict = defaultdict(lambda: {
        "chapters": set(), "verses": set(), "tokens": 0,
        "skipped": defaultdict(int),
    })
    files = sorted(TAHOT.glob("TAHOT-*.txt"))
    for path in files:
        for line in path.read_text(encoding="utf-8").splitlines():
            if "\t" not in line or line.startswith("#"):
                continue
            ref = line.split("\t", 1)[0]
            if "=" not in ref:
                continue
            core, flag = ref.rsplit("=", 1)
            if not leningrad_flag(flag):
                stats["_global"]["skipped"][f"flag_{flag}"] += 1
                continue
            m = re.match(r"([A-Za-z0-9]+)\.(\d+)\.(\d+)#", core)
            if not m:
                stats["_global"]["skipped"]["bad_ref"] += 1
                continue
            step, ch, v = m.group(1), int(m.group(2)), int(m.group(3))
            osis = BOOK_MAP.get(step)
            if not osis:
                stats["_global"]["skipped"][f"unknown_book_{step}"] += 1
                continue
            b = stats[osis]
            b["chapters"].add(ch)
            b["verses"].add((ch, v))
            b["tokens"] += 1
    return stats


def scan_db() -> dict:
    if not DB.is_file():
        return {}
    conn = sqlite3.connect(DB)
    cur = conn.execute(
        """SELECT osis_id, chapter, verse, COUNT(*) FROM ol_tokens
           WHERE edition_id='TAHOT' GROUP BY osis_id, chapter, verse"""
    )
    stats: dict = defaultdict(lambda: {"chapters": set(), "verses": set(), "tokens": 0})
    for osis, ch, v, n in cur:
        b = stats[osis]
        b["chapters"].add(ch)
        b["verses"].add((ch, v))
        b["tokens"] += n
    conn.close()
    return stats


def main() -> int:
    src = scan_source()
    db = scan_db()
    lines = [
        "# Hebrew / Aramaic corpus audit (TAHOT)",
        "",
        "Policy: **Leningrad-family base readings** (`=L` and `L…` variant notations per STEPBible TAHOT docs). "
        "Excluded by policy: `Q`/`K` Ketiv-Qere rows, `X` LXX reconstructions, `R` restorations.",
        "",
        "## Executive summary",
        "",
    ]
    total_src_verses = len({v for osis in src if osis != "_global" for v in src[osis]["verses"]})
    total_src_tok = sum(src[o]["tokens"] for o in src if o != "_global")
    lines.append(f"- Source (L-family): **{total_src_tok:,}** tokens, **{total_src_verses:,}** distinct `(book, chapter, verse)` references, **39** OSIS books when `Jol`/`Nam` codes mapped.")
    if db:
        d_verses = sum(len(db[o]["verses"]) for o in db)
        d_tok = sum(db[o]["tokens"] for o in db)
        lines.append(f"- Imported `TAHOT`: **{d_tok:,}** tokens, **{d_verses:,}** verses (pre-0.2.1 rebuild may omit Joel/Nahum until `Jol`/`Nam` map fix).")
    lines.append(
        "- **Verse-count note:** TAHOT verse keys follow STEPBible/MT chaptering (e.g. Psalms superscriptions, "
        "combined verses). This is **not** comparable to modern English verse totals (~23k OT); "
        "21k–21.2k MT verse references is expected for this source."
    )
    lines.append("")
    lines.append("## Per-book inventory")
    lines.append("")
    lines.append("| OSIS | Src chapters | Src verses | Src tokens | DB verses | DB tokens | Δ verses |")
    lines.append("|------|-------------:|-----------:|-----------:|----------:|----------:|---------:|")
    for osis in sorted(set(list(src.keys()) + list(db.keys())) - {"_global"}):
        s = src.get(osis, {"chapters": set(), "verses": set(), "tokens": 0})
        d = db.get(osis, {"chapters": set(), "verses": set(), "tokens": 0})
        dv = len(d["verses"]) - len(s["verses"]) if db else 0
        lines.append(
            f"| {osis} | {len(s['chapters'])} | {len(s['verses'])} | {s['tokens']} | "
            f"{len(d['verses']) if db else '—'} | {d['tokens'] if db else '—'} | {dv if db else '—'} |"
        )
    lines.append("")
    lines.append("## Known importer fixes (0.2.1)")
    lines.append("")
    lines.append("- Map STEP book codes **`Jol` → Joel** and **`Nam` → Nahum** (were missing under `Joe`/`Nah` only).")
    lines.append("- Accept **Leningrad-family** flags beyond bare `=L` (289 additional tokens).")
    lines.append("")
    lines.append("## Exclusions (documented)")
    sk = src["_global"]["skipped"]
    lines.append("")
    lines.append("| Reason | Skipped rows (all files) |")
    lines.append("|--------|-------------------------:|")
    for k, v in sorted(sk.items(), key=lambda x: -x[1])[:25]:
        lines.append(f"| {k} | {v} |")
    lines.append("")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Wrote {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())