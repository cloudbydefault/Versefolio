#!/usr/bin/env python3
"""Clip Natural Earth assets for the offline Biblical Atlas. Run after acquire-map-sources.sh."""
from __future__ import annotations

import hashlib
import json
import os
import re
import struct
import subprocess
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "data/sources/map/natural-earth-10m"
OUT = ROOT / "public/map/atlas"
MANIFEST = ROOT / "public/map/MANIFEST.json"

# Biblical-world working extent (EPSG:4326). Not a territorial claim.
CLIP_BBOX = (-14.0, 8.0, 68.0, 48.0)  # min_lon, min_lat, max_lon, max_lat
NE_VECTOR_TAG = "v5.1.2"

HYDRO_NAME_PATTERNS = [
    r"Mediterranean",
    r"Red Sea",
    r"Persian Gulf",
    r"Arabian Gulf",
    r"Dead Sea",
    r"Sea of Galilee",
    r"Lake Tiberias",
    r"Lake Urmia",
    r"Nile",
    r"Jordan",
    r"Euphrates",
    r"Tigris",
    r"Orontes",
]

# Cartographic sea labels (positions are modern geographic references; not from river linework).
SUPPLEMENTAL_HYDRO_LABELS = [
    ("Mediterranean Sea", 18.0, 35.0),
    ("Red Sea", 38.5, 22.0),
    ("Persian Gulf", 51.5, 27.0),
]

BIBLICAL_REGION_LABELS = [
    {"name": "Galilee", "lon": 35.45, "lat": 32.85},
    {"name": "Samaria", "lon": 35.2, "lat": 32.25},
    {"name": "Judea", "lon": 35.2, "lat": 31.75},
    {"name": "Canaan", "lon": 35.5, "lat": 32.5},
    {"name": "Moab", "lon": 35.7, "lat": 31.5},
    {"name": "Edom", "lon": 35.6, "lat": 30.5},
    {"name": "Philistia", "lon": 34.6, "lat": 31.5},
    {"name": "Egypt", "lon": 31.0, "lat": 27.0},
    {"name": "Assyria", "lon": 43.0, "lat": 36.0},
    {"name": "Babylonia", "lon": 44.5, "lat": 32.5},
]


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def feature_bbox_coords(coords, acc):
    if not coords:
        return
    if isinstance(coords[0], (int, float)):
        if len(coords) >= 2:
            acc.append((coords[0], coords[1]))
        return
    for part in coords:
        feature_bbox_coords(part, acc)


def geometry_bbox(geom) -> tuple[float, float, float, float] | None:
    acc: list[tuple[float, float]] = []
    feature_bbox_coords(geom.get("coordinates", []), acc)
    if not acc:
        return None
    lons = [p[0] for p in acc]
    lats = [p[1] for p in acc]
    return (min(lons), min(lats), max(lons), max(lats))


def intersects_bbox(fb, bb=CLIP_BBOX) -> bool:
    if fb is None:
        return False
    min_lon, min_lat, max_lon, max_lat = fb
    return not (
        max_lon < bb[0] or min_lon > bb[2] or max_lat < bb[1] or min_lat > bb[3]
    )


def clip_collection(data: dict) -> dict:
    kept = []
    for feat in data.get("features", []):
        fb = geometry_bbox(feat.get("geometry") or {})
        if intersects_bbox(fb):
            kept.append(feat)
    return {"type": "FeatureCollection", "features": kept}


def write_geojson(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps(data, separators=(",", ":"))
    path.write_text(text, encoding="utf-8")


def hydro_labels_from_layers(paths: list[Path]) -> dict:
    labels = []
    seen = set()
    patterns = [re.compile(p, re.I) for p in HYDRO_NAME_PATTERNS]
    for p in paths:
        if not p.is_file():
            continue
        data = json.loads(p.read_text(encoding="utf-8"))
        for feat in data.get("features", []):
            props = feat.get("properties") or {}
            name = props.get("name") or props.get("label") or ""
            if not name or name in seen:
                continue
            if not any(rx.search(name) for rx in patterns):
                continue
            fb = geometry_bbox(feat.get("geometry") or {})
            if fb is None:
                continue
            lon = (fb[0] + fb[2]) / 2
            lat = (fb[1] + fb[3]) / 2
            if not intersects_bbox((fb[0], fb[1], fb[2], fb[3])):
                continue
            seen.add(name)
            labels.append(
                {
                    "type": "Feature",
                    "properties": {"name": name, "kind": "hydro"},
                    "geometry": {"type": "Point", "coordinates": [lon, lat]},
                }
            )
    return {"type": "FeatureCollection", "features": labels}


def biblical_regions_geojson() -> dict:
    return {
        "type": "FeatureCollection",
        "features": [
            {
                "type": "Feature",
                "properties": {
                    "name": r["name"],
                    "kind": "biblical_region",
                    "note": "Modern reference label; not a historical boundary.",
                },
                "geometry": {"type": "Point", "coordinates": [r["lon"], r["lat"]]},
            }
            for r in BIBLICAL_REGION_LABELS
        ],
    }


def crop_relief_png(src: Path, dest: Path) -> bool:
    """Crop NE1_50M shaded relief to CLIP_BBOX using macOS sips + python PNG crop."""
    if not src.is_file():
        return False
    dest.parent.mkdir(parents=True, exist_ok=True)
    # NE equirectangular: lon -180..180, lat 90..-90, image typically 2:1
    try:
        from PIL import Image  # type: ignore
    except ImportError:
        print("PIL not installed; skipping terrain (pip install pillow)", file=sys.stderr)
        return False
    im = Image.open(src)
    w, h = im.size
    min_lon, min_lat, max_lon, max_lat = CLIP_BBOX

    def lon_to_x(lon: float) -> int:
        return int((lon + 180) / 360 * w)

    def lat_to_y(lat: float) -> int:
        return int((90 - lat) / 180 * h)

    x0, x1 = lon_to_x(min_lon), lon_to_x(max_lon)
    y0, y1 = lat_to_y(max_lat), lat_to_y(min_lat)
    x0, x1 = max(0, x0), min(w, x1)
    y0, y1 = max(0, y0), min(h, y1)
    cropped = im.crop((x0, y0, x1, y1))
    dest_webp = dest.with_suffix(".webp")
    cropped.save(dest_webp, "WEBP", quality=82, method=6)
    meta = {
        "bounds": list(CLIP_BBOX),
        "format": "webp",
        "source": "Natural Earth 1:50m shaded relief (NE1_50M_SR_W_CB)",
    }
    (dest.parent / "terrain-biblical.meta.json").write_text(
        json.dumps(meta, indent=2), encoding="utf-8"
    )
    return True


def copy_world_overview():
    world = OUT / "world"
    world.mkdir(parents=True, exist_ok=True)
    for name in [
        "ne_110m_land.geojson",
        "ne_110m_ocean.geojson",
        "ne_110m_rivers_lake_centerlines.geojson",
        "ne_110m_lakes.geojson",
    ]:
        src = ROOT / "public/map" / name
        if src.is_file():
            dest = world / name
            if not dest.exists() or dest.stat().st_mtime < src.stat().st_mtime:
                dest.write_bytes(src.read_bytes())


def mapshaper_clip(src: Path, dest: Path) -> bool:
    cmd = [
        "npx",
        "--yes",
        "mapshaper",
        str(src),
        "-clip",
        f"bbox={CLIP_BBOX[0]},{CLIP_BBOX[1]},{CLIP_BBOX[2]},{CLIP_BBOX[3]}",
        "-rewind",
        "-o",
        f"format=geojson",
        str(dest),
    ]
    try:
        subprocess.run(cmd, check=True, cwd=ROOT, capture_output=True, text=True)
        return dest.is_file()
    except (subprocess.CalledProcessError, FileNotFoundError) as e:
        print(f"mapshaper clip failed for {src.name}: {e}", file=sys.stderr)
        return False


def main() -> int:
    if not SRC.is_dir():
        print(
            "Missing staged sources. Run: bash scripts/acquire-map-sources.sh",
            file=sys.stderr,
        )
        return 1

    region = OUT / "region"
    inputs = [
        "ne_10m_land.geojson",
        "ne_10m_ocean.geojson",
        "ne_10m_rivers_lake_centerlines.geojson",
        "ne_10m_lakes.geojson",
        "ne_10m_coastline.geojson",
    ]
    hydro_paths = []
    for name in inputs:
        src = SRC / name
        if not src.is_file():
            print(f"skip missing {name}", file=sys.stderr)
            continue
        out_name = name.replace("ne_10m_", "ne10m_")
        out_path = region / out_name
        if mapshaper_clip(src, out_path):
            print(f"clipped {out_path.relative_to(ROOT)} ({out_path.stat().st_size} bytes)")
        else:
            data = json.loads(src.read_text(encoding="utf-8"))
            write_geojson(out_path, clip_collection(data))
            print(f"wrote bbox-filtered {out_path.relative_to(ROOT)} ({out_path.stat().st_size} bytes)")
        if "river" in name or "lake" in name or "ocean" in name:
            hydro_paths.append(out_path)

    hydro = hydro_labels_from_layers(hydro_paths)
    for name, lon, lat in SUPPLEMENTAL_HYDRO_LABELS:
        hydro["features"].append(
            {
                "type": "Feature",
                "properties": {"name": name, "kind": "hydro", "source": "cartographic_label"},
                "geometry": {"type": "Point", "coordinates": [lon, lat]},
            }
        )
    write_geojson(OUT / "hydro-labels.geojson", hydro)
    write_geojson(OUT / "biblical-regions.geojson", biblical_regions_geojson())
    copy_world_overview()

    terrain_ok = crop_relief_png(
        SRC / "NE1_50M_SR_W_CB.png", OUT / "terrain-biblical.webp"
    )

    files = {}
    for path in OUT.rglob("*"):
        if path.is_file() and path.name != "MANIFEST.json":
            files[str(path.relative_to(ROOT))] = {
                "bytes": path.stat().st_size,
                "sha256": sha256_file(path),
            }

    static_script = ROOT / "scripts/render-static-atlas-maps.py"
    if static_script.is_file():
        subprocess.run([sys.executable, str(static_script)], check=True, cwd=ROOT)
        for path in (OUT / "static").rglob("*"):
            if path.is_file():
                files[str(path.relative_to(ROOT))] = {
                    "bytes": path.stat().st_size,
                    "sha256": sha256_file(path),
                }

    manifest = {
        "version": "0.4.0-beta.1-atlas-1",
        "ne_vector_release": NE_VECTOR_TAG,
        "clip_bbox": list(CLIP_BBOX),
        "terrain_built": terrain_ok,
        "static_atlas_built": (OUT / "static/manifest.json").is_file(),
        "files": files,
    }
    MANIFEST.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    total = sum(m["bytes"] for m in files.values())
    print(f"Atlas assets: {len(files)} files, {total / 1_048_576:.2f} MiB")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())