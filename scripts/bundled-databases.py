#!/usr/bin/env python3
"""Prepare generated SQLite resources before bundling, or audit a sealed app read-only."""
import argparse
from contextlib import closing
from pathlib import Path
import sqlite3
import sys

ROOT = Path(__file__).resolve().parents[1]
DATABASES = ("scripture.sqlite", "reference.sqlite")
SUFFIXES = ("-wal", "-shm", "-journal")


def audit(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"{path}: expected a regular database file")
    with path.open("rb") as db_file:
        header = db_file.read(20)
    if header[:16] != b"SQLite format 3\0" or header[18:20] != b"\x01\x01":
        raise ValueError(f"{path}: expected standalone rollback-mode SQLite")
    for suffix in SUFFIXES:
        sidecar = path.with_name(path.name + suffix)
        if sidecar.exists() or sidecar.is_symlink():
            raise ValueError(f"Unexpected SQLite sidecar: {sidecar}")


def prepare(path):
    if path.resolve() != path or not path.is_file():
        raise ValueError(f"{path}: expected a generated, non-symlink database")
    with closing(sqlite3.connect(path.as_uri() + "?mode=rw", uri=True, timeout=5)) as db:
        # Never discard WAL files: flush pending frames, then persist DELETE mode.
        busy, frames, written = db.execute("PRAGMA wal_checkpoint(TRUNCATE)").fetchone()
        if busy or frames != written:
            raise ValueError(f"{path}: checkpoint incomplete ({busy}, {frames}, {written})")
        if db.execute("PRAGMA journal_mode=DELETE").fetchone()[0] != "delete":
            raise ValueError(f"{path}: failed to leave WAL mode")
        if db.execute("PRAGMA integrity_check").fetchall() != [("ok",)]:
            raise ValueError(f"{path}: integrity_check failed")
    audit(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--prepare", nargs="?", const="all", choices=("all", *DATABASES),
                      help="checkpoint generated databases under src-tauri/resources only")
    mode.add_argument("--app", type=Path, help="audit the application without opening SQLite")
    args = parser.parse_args()
    if args.app:
        for path in (args.app / "Contents").rglob("*"):
            if path.name.endswith(tuple(".sqlite" + suffix for suffix in SUFFIXES)):
                raise ValueError(f"Unexpected SQLite sidecar inside application: {path}")
    resources = (ROOT / "src-tauri/resources" if args.prepare
                 else args.app / "Contents/Resources/resources")
    for name in DATABASES if args.prepare in (None, "all") else (args.prepare,):
        path = resources / name
        (prepare if args.prepare else audit)(path)
        print(f"OK standalone SQLite: {path}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, sqlite3.Error, ValueError) as error:
        sys.exit(f"ERROR: {error}")
