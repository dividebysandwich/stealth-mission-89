"""Gives the classic ships of the theater files the part of their hull under water, which shows
when they rock in a sea (their hulls ended at the waterline, open below), and turns over the bow
plate that faced inwards on one side:

    python3 tools/models/keels.py [theater ...]     (default: every theater file)

Every detail level with the hull gets a child node `<level>_keel`: from the waterline's outline
down to a narrower flat bottom. A ship that has one is left alone, so it is safe to run twice;
run it after splicing a ship from its master (splice_model.py). The game's collision planes and
the wake are not touched. tools/models/placed.py copies its ships from these files, with keels.
"""

import glob
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import glbio  # noqa: E402

MODELS = os.path.join(HERE, "..", "..", "assets", "models")
THEATERS = os.path.join(HERE, "..", "..", "assets", "theaters")
WAKE = "pal_057"
# The hull's paint under water, the near-black of the strake over it.
PAINT = "pal_239"
# How deep: the larger of these shares of the beam and of the length (more than a ship's draught:
# a small hull's bow lifts far out of a high sea).
DEPTH_BEAM, DEPTH_LENGTH = 0.5, 0.06
# The bottom's half width by the waterline's, and how much shorter it is.
BOTTOM_WIDTH, BOTTOM_LENGTH = 0.6, 0.94
# A point on the waterline narrower than this share of the outline is not the hull's side.
INSIDE = 0.9
# On the waterline: this near to height 0.
LINE = 0.05


def array(g, b, i):
    a = g["accessors"][i]
    v = g["bufferViews"][a["bufferView"]]
    t = {5126: "<f4", 5123: "<u2", 5125: "<u4", 5121: "u1"}[a["componentType"]]
    n = {"SCALAR": 1, "VEC3": 3}[a["type"]]
    at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
    return np.frombuffer(b, t, a["count"] * n, at).reshape(-1, n)


def accessor(g, blob, data, kind, component, **more):
    """New data in the file: its accessor's number."""
    blob.extend(b"\0" * (-len(blob) % 4))
    raw = data.tobytes()
    g["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(raw)})
    blob.extend(raw)
    view = len(g["bufferViews"]) - 1
    g["accessors"].append({"bufferView": view, "componentType": component, "count": len(data), "type": kind, **more})
    return len(g["accessors"]) - 1


def ships(theater):
    """The model numbers of a theater's ships (the world's object category 12 or 13)."""


    path = os.path.join(HERE, "..", "..", "assets", "mission", "theaters", f"{theater}.json")
    classes = json.load(open(path))["world"]["shape_class"]
    return [i for i, c in enumerate(classes) if c & 0xF in (12, 13)]


def hull_triangles(g, b, mesh):
    """The mesh's triangles, and each one's primitive and place in its indices."""
    tris, places = [], []
    for p in g["meshes"][mesh]["primitives"]:
        if p.get("mode", 4) != 4 or g["materials"][p["material"]]["name"] == WAKE:
            continue
        points = array(g, b, p["attributes"]["POSITION"])
        index = array(g, b, p["indices"])
        for k in range(0, len(index), 3):
            tris.append(points[index[k:k + 3, 0]])
            places.append((p, k))
    return np.array(tris, float), places


def normal(t):
    return np.cross(t[1] - t[0], t[2] - t[0])


def turn_plates(g, blob, tris, places, along, across, deck):
    """Turns over the plates of the hull that face inwards: of its sides those whose mirror image
    on the other side faces out, and those of its ends; how many. (The turned indices are written
    anew: models with the same ones share them in the file.)"""
    mirror = np.ones(3)
    mirror[across] = -1.0
    ends = tris[:, :, along].min(), tris[:, :, along].max()
    near = 0.03 * (ends[1] - ends[0])

    def facing(t):
        """Its side (or end), and whether it faces out there; None: not a plate of the hull."""
        n = normal(t)
        n = n / max(np.linalg.norm(n), 1e-9)
        if abs(n[1]) > 0.8 or t[:, 1].max() > deck:
            return None
        if abs(n[across]) > 0.3:
            side = t[:, across].mean()
            return ("side", bool(n[across] * side > 0)) if abs(side) > 0.1 else None
        x = t[:, along].mean()
        end = -1 if x < ends[0] + near else 1 if x > ends[1] - near else 0
        return ("end", bool(n[along] * end > 0)) if end else None

    def same(t, u):
        """The same corners, in any order."""
        return all(np.abs(u - p).max(1).min() < 0.2 for p in t)

    faces = [facing(t) for t in tris]
    out = [t for t, f in zip(tris, faces) if f and f[1]]
    turned = []
    for t, f, place in zip(tris, faces, places):
        if f is None or f[1] or any(same(t, u) for u in out):
            continue
        if f[0] == "end" or any(same(t * mirror, u) for u in out):
            turned.append(place)
    primitives = {id(p): p for p, _ in turned}
    for p in primitives.values():
        index = array(g, bytes(blob), p["indices"]).copy()
        for q, k in turned:
            if q is p:
                index[[k + 1, k + 2]] = index[[k + 2, k + 1]]
        kind = g["accessors"][p["indices"]]["componentType"]
        p["indices"] = accessor(g, blob, index, "SCALAR", kind)
    return len(turned)


def outline(tris, along, across):
    """The hull on the waterline: stations (along, half width) from one end to the other."""
    points = tris.reshape(-1, 3)
    points = points[np.abs(points[:, 1]) < LINE]
    widths = {}
    for p in points:
        x = round(float(p[along]), 1)
        widths[x] = max(widths.get(x, 0.0), abs(float(p[across])))
    line = sorted(widths.items())
    # Its convex outline; a station well inside that is something inside the hull.
    hull = []
    for s in line:
        while len(hull) > 1 and (hull[-1][1] - hull[-2][1]) * (s[0] - hull[-2][0]) <= (
            s[1] - hull[-2][1]
        ) * (hull[-1][0] - hull[-2][0]):
            hull.pop()
        hull.append(s)
    x, w = zip(*hull)
    return [s for s in line if s in hull or s[1] >= INSIDE * np.interp(s[0], x, w)]


def keel(line, along, across):
    """The triangles from the waterline down to the bottom."""
    beam, length = 2 * max(w for _, w in line), line[-1][0] - line[0][0]
    depth = max(DEPTH_BEAM * beam, DEPTH_LENGTH * length)
    middle = (line[0][0] + line[-1][0]) / 2

    def at(x, w, y):
        p = np.zeros(3, np.float32)
        p[along], p[across], p[1] = x, w, y
        return p

    top = lambda s, side: at(s[0], side * s[1], 0.0)
    low = lambda s, side: at(middle + (s[0] - middle) * BOTTOM_LENGTH, side * s[1] * BOTTOM_WIDTH, -depth)
    out = []

    def quad(a, b, c, d, away):
        for t in ((a, b, c), (a, c, d)):
            n = normal(t)
            if np.linalg.norm(n) > 1e-4:
                out.append(t if n @ away > 0 else (t[0], t[2], t[1]))

    for s, e in zip(line, line[1:]):
        for side in (-1, 1):
            quad(top(s, side), top(e, side), low(e, side), low(s, side), at(0, side, 0))
        quad(low(s, -1), low(e, -1), low(e, 1), low(s, 1), at(0, 0, -1))
    for s, way in ((line[0], -1), (line[-1], 1)):
        quad(top(s, -1), top(s, 1), low(s, 1), low(s, -1), at(way, 0, 0))
    return np.array(out, "<f4").reshape(-1, 3), depth


def add_mesh(g, blob, name, points):
    """A mesh of these triangle corners, painted PAINT: its number."""
    names = [m["name"] for m in g["materials"]]
    if PAINT not in names:
        g["materials"].append(dict(g["materials"][0], name=PAINT))
        names.append(PAINT)

    position = accessor(g, blob, points, "VEC3", 5126, min=points.min(0).tolist(), max=points.max(0).tolist())
    indices = accessor(g, blob, np.arange(len(points), dtype="<u2"), "SCALAR", 5123)
    primitive = {"attributes": {"POSITION": position}, "indices": indices, "material": names.index(PAINT)}
    g["meshes"].append({"name": name, "primitives": [primitive]})
    return len(g["meshes"]) - 1


def theater_file(theater):
    path = os.path.join(MODELS, f"{theater}.glb")
    g, binary = glbio.read(path)
    blob, changed, done = bytearray(binary), False, set()
    names = {n["name"]: n for n in g["nodes"]}
    for number in ships(theater):
        root = f"{theater}_{number:03}"
        for lod in range(4):
            level = names.get(f"{root}_lod{lod}")
            if level is None or "mesh" not in level or f"{level['name']}_keel" in names:
                continue
            assert not any(k in level for k in ("translation", "rotation", "scale", "matrix")), level["name"]
            tris, places = hull_triangles(g, bytes(blob), level["mesh"])
            if not len(tris) or tris[:, :, 1].max() < 1.0 or tris[:, :, 1].min() < -LINE:
                continue
            size = np.ptp(tris.reshape(-1, 3), axis=0)
            along, across = (0, 2) if size[0] > size[2] else (2, 0)
            line = outline(tris, along, across)
            if len(line) < 3 or line[-1][0] - line[0][0] < 0.8 * size[along]:
                print(f"{level['name']}: no hull on the waterline, left alone")
                continue
            turned = 0
            if level["mesh"] not in done:
                done.add(level["mesh"])
                turned = turn_plates(g, blob, tris, places, along, across, 0.4 * tris[:, :, 1].max())
            points, depth = keel(line, along, across)
            name = f"{level['name']}_keel"
            g["nodes"].append({"name": name, "mesh": add_mesh(g, blob, name, points)})
            level.setdefault("children", []).append(len(g["nodes"]) - 1)
            changed = True
            print(f"{name}: {len(line)} stations, {depth:.1f} deep, {len(points) // 3} faces, {turned} plates turned")
    if changed:
        g["buffers"] = [{"byteLength": len(blob) + (-len(blob) % 4)}]
        glbio.write(path, g, bytes(blob))


if __name__ == "__main__":
    every = sorted(os.path.basename(p)[:-4] for p in glob.glob(os.path.join(THEATERS, "*.ron")))
    for t in sys.argv[1:] or every:
        theater_file(t)
