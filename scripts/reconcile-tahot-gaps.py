#!/usr/bin/env python3
"""Explain TAHOT source vs DB gaps (Milestone 0.2.2)."""
from __future__ import annotations

import json
import sqlite3
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TAHOT = ROOT / "data/sources/stepbible"
DB = ROOT / "src-tauri/resources/scripture.sqlite"
OUT = ROOT / "docs/TAHOT_RECONCILIATION.json"

BOOK_MAP = {
    "Gen": "Gen", "Exo": "Exod", "Lev": "Lev", "Num": "Num", "Deu": "Deut",
    "Jos": "Josh", "Jdg": "Judg", "Rut": "Ruth", "1Sa": "1Sam", "2Sa": "2Sam",
    "1Ki": "1Kgs", "2Ki": "2Kgs", "1Ch": "1Chr", "2Ch": "2Chr", "Ezr": "Ezra",
    "Neh": "Neh", "Est": "Esth", "Job": "Job", "Psa": "Ps", "Pro": "Prov",
    "Ecc": "Eccl", "Sng": "Song", "Isa": "Isa", "Jer": "Jer", "Lam": "Lam",
    "Ezk": "Ezek", "Dan": "Dan", "Hos": "Hos", "Jol": "Joel", "Amo": "Amos",
    "Oba": "Obad", "Jon": "Jonah", "Mic": "Mic", "Nam": "Nah", "Nah": "Nah",
    "Hab": "Hab", "Zep": "Zeph", "Hag": "Hag", "Zec": "Zech", "Mal": "Mal",
}


def leningrad(flag: str) -> bool:
    f = flag.strip()
    if f == "L":
        return True
    if f.startswith("L") and f not in ("X", "R") and not f.startswith("Q") and not f.startswith("K"):
        return True
    return False


def parse_ref(ref: str) -> dict | None:
    if "=" not in ref or "#" not in ref or "." not in ref:
        return None
    ref_core, flag = ref.rsplit("=", 1)
    before, after = ref_core.split("#", 1)
    book, tail = before.split(".", 1)
    if "." not in tail:
        return None
    ch_s, vl = tail.split(".", 1)
    try:
        ch = int(ch_s.strip())
    except ValueError:
        return None
    return {
        "book": book,
        "chapter": ch,
        "verse_label": vl,
        "position": after.split("=", 1)[0],
        "flag": flag,
    }


def verse_sort_key(vl: str) -> int:
    digits = ""
    for c in vl:
        if c.isdigit():
            digits += c
        else:
            break
    return int(digits) if digits else 0


def scan_source() -> tuple[set[tuple], int, list, Counter]:
    keys: set[tuple[str, int, str]] = set()
    tokens = 0
    sort0: list[tuple] = []
    reasons = Counter()
    for path in sorted(TAHOT.glob("TAHOT-*.txt")):
        for line in path.read_text(encoding="utf-8").splitlines():
            if "\t" not in line:
                continue
            ref = line.split("\t", 1)[0]
            p = parse_ref(ref)
            if not p:
                reasons["unparsed_ref"] += 1
                continue
            if not leningrad(p["flag"]):
                reasons[f"excluded_flag_{p['flag'][:20]}"] += 1
                continue
            osis = BOOK_MAP.get(p["book"])
            if not osis:
                reasons[f"unknown_book_{p['book']}"] += 1
                continue
            sk = verse_sort_key(p["verse_label"])
            if sk == 0:
                sort0.append((osis, p["chapter"], p["verse_label"], ref))
                reasons["importer_skip_sort_key_0"] += 1
            keys.add((osis, p["chapter"], p["verse_label"]))
            tokens += 1
    return keys, tokens, sort0, reasons


def scan_db() -> tuple[set[tuple], int]:
    if not DB.is_file():
        return set(), 0
    conn = sqlite3.connect(DB)
    keys: set[tuple[str, int, str]] = set()
    tokens = 0
    for osis, ch, vl, n in conn.execute(
        """SELECT osis_id, chapter,
                  COALESCE(NULLIF(verse_label,''), CAST(verse AS TEXT)), COUNT(*)
           FROM ol_tokens WHERE edition_id='TAHOT' GROUP BY 1,2,3"""
    ):
        keys.add((osis, ch, vl))
        tokens += n
    conn.close()
    return keys, tokens


def main() -> None:
    src_keys, src_tok, sort0, src_reasons = scan_source()
    db_keys, db_tok = scan_db()
    missing = sorted(src_keys - db_keys)
    extra = sorted(db_keys - src_keys)
    # missing that would import if sort_key fixed
    importer_eligible_missing = [
        k for k in missing if verse_sort_key(k[2]) != 0
    ]
    report = {
        "source_verse_labels": len(src_keys),
        "source_tokens": src_tok,
        "db_verse_labels": len(db_keys),
        "db_tokens": db_tok,
        "missing_verse_labels": len(missing),
        "extra_verse_labels": len(extra),
        "verse_sort_key_zero_rows": len(sort0),
        "importer_eligible_missing": len(importer_eligible_missing),
        "exclusion_summary": dict(src_reasons.most_common(30)),
        "sort_key_zero_samples": sort0[:40],
        "missing_samples": missing[:40],
        "extra_samples": extra[:20],
    }
    OUT.write_text(json.dumps(report, indent=2), encoding="utf-8")
    print(json.dumps({k: report[k] for k in report if k.endswith("labels") or k.endswith("tokens") or "missing" in k or "zero" in k}, indent=2))
    print(f"Wrote {OUT}")


if __name__ == "__main__":
    main()