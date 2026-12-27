#!/usr/bin/env python3
"""Render offline static atlas map images from Natural Earth GeoJSON (build-time only)."""
from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
ATLAS = ROOT / "public/map/atlas"
OUT = ATLAS / "static"
MANIFEST_PATH = OUT / "manifest.json"

# Cartographic palette (conventional atlas style).
OCEAN = (74, 144, 196)
LAND = (232, 220, 200)
LAND_STROKE = (180, 165, 140)
WATER_INLAND = (106, 159, 185)
RIVER = (90, 130, 160)
HYDRO_LABEL = (40, 80, 110)
REGION_LABEL = (90, 75, 55)

STATIC_VIEWS = [
    {"id": "world", "label": "Biblical World", "lon": (-14, 68), "lat": (8, 48), "detail": "world", "tier": "overview"},
    {"id": "israel", "label": "Israel and Judah", "lon": (34, 36.8), "lat": (29.5, 33.5), "detail": "region", "tier": "overview"},
    {"id": "galilee", "label": "Galilee and Samaria", "lon": (34.8, 36.2), "lat": (31.8, 33.4), "detail": "region", "tier": "overview"},
    {"id": "egypt", "label": "Egypt and Sinai", "lon": (24, 36), "lat": (22, 32), "detail": "region", "tier": "overview"},
    {"id": "mesopotamia", "label": "Mesopotamia", "lon": (40, 52), "lat": (30, 38), "detail": "region", "tier": "overview"},
    {"id": "anatolia", "label": "Asia Minor and Greece", "lon": (20, 32), "lat": (34, 42), "detail": "region", "tier": "overview"},
    {
        "id": "jerusalem_judea",
        "label": "Jerusalem and Judea",
        "lon": (35.05, 35.55),
        "lat": (31.55, 32.05),
        "detail": "region",
        "tier": "study",
    },
    {
        "id": "galilee_sea",
        "label": "Sea of Galilee",
        "lon": (35.42, 35.78),
        "lat": (32.62, 33.05),
        "detail": "region",
        "tier": "study",
    },
    {
        "id": "samaria_central",
        "label": "Central Samaria",
        "lon": (35.12, 35.48),
        "lat": (32.02, 32.48),
        "detail": "region",
        "tier": "study",
    },
    {
        "id": "jordan_valley",
        "label": "Jordan Valley and Dead Sea",
        "lon": (35.22, 35.72),
        "lat": (31.32, 32.72),
        "detail": "region",
        "tier": "study",
    },
]

BASE_WIDTH = 1600


def load_font(size: int) -> ImageFont.ImageFont:
    candidates = [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for path in candidates:
        if Path(path).is_file():
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def feature_bbox_coords(coords, acc: list[tuple[float, float]]) -> None:
    if not coords:
        return
    if isinstance(coords[0], (int, float)):
        if len(coords) >= 2:
            acc.append((float(coords[0]), float(coords[1])))
        return
    for part in coords:
        feature_bbox_coords(part, acc)


def feature_bbox(geom) -> tuple[float, float, float, float] | None:
    acc: list[tuple[float, float]] = []
    feature_bbox_coords(geom.get("coordinates", []), acc)
    if not acc:
        return None
    lons = [p[0] for p in acc]
    lats = [p[1] for p in acc]
    return min(lons), min(lats), max(lons), max(lats)


def intersects_bbox(fb, lon: tuple[float, float], lat: tuple[float, float]) -> bool:
    min_lon, min_lat, max_lon, max_lat = lon[0], lat[0], lon[1], lat[1]
    return not (fb[2] < min_lon or fb[0] > max_lon or fb[3] < min_lat or fb[1] > max_lat)


def project(
    lon: float,
    lat: float,
    lon_b: tuple[float, float],
    lat_b: tuple[float, float],
    width: int,
    height: int,
) -> tuple[float, float]:
    min_lon, max_lon = lon_b
    min_lat, max_lat = lat_b
    x = (lon - min_lon) / (max_lon - min_lon) * width
    y = (max_lat - lat) / (max_lat - min_lat) * height
    return x, y


def rings_from_geometry(geom) -> list[list[tuple[float, float]]]:
    gtype = geom.get("type")
    coords = geom.get("coordinates") or []
    rings: list[list[tuple[float, float]]] = []

    def ring_points(ring) -> list[tuple[float, float]]:
        return [(float(c[0]), float(c[1])) for c in ring if len(c) >= 2]

    if gtype == "Polygon":
        for ring in coords:
            rings.append(ring_points(ring))
    elif gtype == "MultiPolygon":
        for poly in coords:
            for ring in poly:
                rings.append(ring_points(ring))
    elif gtype == "LineString":
        rings.append(ring_points(coords))
    elif gtype == "MultiLineString":
        for line in coords:
            rings.append(ring_points(line))
    return rings


def load_geojson(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def layer_paths(detail: str, kind: str) -> Path:
    if detail == "world":
        folder = ATLAS / "world"
        mapping = {
            "land": "ne_110m_land.geojson",
            "ocean": "ne_110m_ocean.geojson",
            "lakes": "ne_110m_lakes.geojson",
            "rivers": "ne_110m_rivers_lake_centerlines.geojson",
        }
    else:
        folder = ATLAS / "region"
        mapping = {
            "land": "ne10m_land.geojson",
            "ocean": "ne10m_ocean.geojson",
            "lakes": "ne10m_lakes.geojson",
            "rivers": "ne10m_rivers_lake_centerlines.geojson",
        }
    return folder / mapping[kind]


def draw_layers(
    draw: ImageDraw.ImageDraw,
    lon_b: tuple[float, float],
    lat_b: tuple[float, float],
    width: int,
    height: int,
    detail: str,
) -> None:
    draw.rectangle((0, 0, width, height), fill=OCEAN)

    for kind, fill, outline, width_px in (
        ("ocean", OCEAN, None, 0),
        ("land", LAND, LAND_STROKE, 1),
        ("lakes", WATER_INLAND, None, 0),
    ):
        path = layer_paths(detail, kind)
        if not path.is_file():
            continue
        data = load_geojson(path)
        for feat in data.get("features", []):
            geom = feat.get("geometry") or {}
            fb = feature_bbox(geom)
            if fb and not intersects_bbox(fb, lon_b, lat_b):
                continue
            for ring in rings_from_geometry(geom):
                if len(ring) < 3 and kind != "ocean":
                    continue
                pts = [project(lon, lat, lon_b, lat_b, width, height) for lon, lat in ring]
                if kind == "rivers":
                    continue
                if len(pts) >= 3:
                    draw.polygon(pts, fill=fill, outline=outline, width=width_px)

    rivers_path = layer_paths(detail, "rivers")
    if rivers_path.is_file():
        data = load_geojson(rivers_path)
        for feat in data.get("features", []):
            geom = feat.get("geometry") or {}
            fb = feature_bbox(geom)
            if fb and not intersects_bbox(fb, lon_b, lat_b):
                continue
            for ring in rings_from_geometry(geom):
                if len(ring) < 2:
                    continue
                pts = [project(lon, lat, lon_b, lat_b, width, height) for lon, lat in ring]
                draw.line(pts, fill=RIVER, width=1)


def draw_labels(
    draw: ImageDraw.ImageDraw,
    lon_b: tuple[float, float],
    lat_b: tuple[float, float],
    width: int,
    height: int,
) -> None:
    hydro = load_geojson(ATLAS / "hydro-labels.geojson")
    font_h = load_font(14)
    font_r = load_font(11)
    for feat in hydro.get("features", []):
        props = feat.get("properties") or {}
        name = props.get("name") or ""
        geom = feat.get("geometry") or {}
        if geom.get("type") != "Point":
            continue
        lon, lat = geom["coordinates"][:2]
        if not (lon_b[0] <= lon <= lon_b[1] and lat_b[0] <= lat <= lat_b[1]):
            continue
        x, y = project(lon, lat, lon_b, lat_b, width, height)
        draw.text((x, y), name, fill=HYDRO_LABEL, font=font_h, anchor="ls")

    regions = load_geojson(ATLAS / "biblical-regions.geojson")
    for feat in regions.get("features", []):
        props = feat.get("properties") or {}
        name = (props.get("name") or "").upper()
        geom = feat.get("geometry") or {}
        if geom.get("type") != "Point":
            continue
        lon, lat = geom["coordinates"][:2]
        if not (lon_b[0] <= lon <= lon_b[1] and lat_b[0] <= lat <= lat_b[1]):
            continue
        x, y = project(lon, lat, lon_b, lat_b, width, height)
        draw.text((x, y), name, fill=REGION_LABEL, font=font_r, anchor="ls")


def render_view(view: dict) -> dict:
    lon_b = view["lon"]
    lat_b = view["lat"]
    lon_span = lon_b[1] - lon_b[0]
    lat_span = lat_b[1] - lat_b[0]
    width = BASE_WIDTH
    height = max(400, int(width * lat_span / lon_span))
    img = Image.new("RGB", (width, height), OCEAN)
    draw = ImageDraw.Draw(img)
    draw_layers(draw, lon_b, lat_b, width, height, view["detail"])

    OUT.mkdir(parents=True, exist_ok=True)
    png_name = f"{view['id']}.png"
    png_path = OUT / png_name
    img.save(png_path, "PNG", optimize=True)

    return {
        "id": view["id"],
        "label": view["label"],
        "image": f"/map/atlas/static/{png_name}",
        "width": width,
        "height": height,
        "bounds": {
            "west": lon_b[0],
            "east": lon_b[1],
            "south": lat_b[0],
            "north": lat_b[1],
        },
        "projection": "equirectangular",
        "tier": view.get("tier", "overview"),
    }


def verify_geography(entries: list[dict]) -> None:
    checks = [
        ("world", 31.7683, 35.2137, "Jerusalem"),
        ("israel", 31.7683, 35.2137, "Jerusalem"),
        ("jerusalem_judea", 31.7683, 35.2137, "Jerusalem study"),
        ("mesopotamia", 32.54, 44.42, "Babylon"),
        ("egypt", 30.04, 31.24, "Cairo"),
    ]
    index = {e["id"]: e for e in entries}
    for view_id, lat, lon, name in checks:
        e = index[view_id]
        b = e["bounds"]
        assert b["west"] <= lon <= b["east"] and b["south"] <= lat <= b["north"], (
            f"{name} outside {view_id} bounds"
        )
        x_pct = (lon - b["west"]) / (b["east"] - b["west"]) * 100
        y_pct = (b["north"] - lat) / (b["north"] - b["south"]) * 100
        assert 0 <= x_pct <= 100 and 0 <= y_pct <= 100, f"{name} projection percent invalid on {view_id}"


def main() -> int:
    entries = [render_view(v) for v in STATIC_VIEWS]
    verify_geography(entries)
    manifest = {
        "version": "0.4.0-beta.1-static-atlas-2",
        "views": entries,
        "attribution": "Basemap © Natural Earth (physical vectors, offline render)",
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"Wrote {len(entries)} static atlas maps to {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())