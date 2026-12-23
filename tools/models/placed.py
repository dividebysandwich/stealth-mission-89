"""Builds the models of what a custom mission's author places anywhere on the map (ships, the
forward arming and refuelling point) into assets/models/placed.glb, from the theater libraries'
and the escort's models (no Blender needed, numpy only):

    python3 tools/models/placed.py assets/models/placed.glb

The simulation draws them as its ground units (src/sim_render.rs `unit_node`), so they are in
the aircraft models' units (`K` to the metre), the bow to the north (-z in the file), each at
its real length. `_s1v0` is the ship afloat, `_s1v1` sunk to its decks, burnt out and heeled
over (state slot 1, destroyed); the wake (`pal_057`) is drawn only under way (slot 26).
"""

import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import glbio  # noqa: E402

MODELS = os.path.join(HERE, "..", "..", "assets", "models")
# Model units to the metre (tools/models/air_defence.py).
K = 16.384
MAX_DIST = 32769
WAKE = "pal_057"
WAKE_SLOT = 26
BURNT = ["pal_236", "pal_237", "pal_238", "pal_239"]
RADIUS = 1.2
# The wakes (the scenery ships' own are the sea's colour, and drowned by its waves): foam this
# high (m) over the water.
FOAM = "pal_224"
WAKE_HEIGHT = 0.4

# (file, model, the way its bow points in the file (degrees clockwise from north), the hull's
# length in its units, metres).
SHIPS = [
    ("ships", 0, 0, 78.1, 153.9),  # Arleigh Burke class destroyer
    ("cuba", 18, 180, 240.0, 156.0),  # destroyer
    ("north_cape", 77, 0, 96.0, 123.5),  # Krivak class frigate
    ("cuba", 53, 90, 256.0, 59.0),  # missile boat
    ("cuba", 70, 90, 128.0, 135.0),  # cargo ship
    ("cuba", 49, 90, 256.0, 240.0),  # tanker
]
# The forward arming and refuelling point (tools/theater/models.py `farp`, level 1 units).
FARP = ("ukraine", 126, 0.48828125)


class Out:
    """The file being written."""

    def __init__(self):
        self.blob = bytearray()
        self.g = {
            "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"name": "Scene", "nodes": []}],
            "nodes": [], "meshes": [], "accessors": [], "bufferViews": [], "materials": [],
        }
        self.materials = {}

    def material(self, m):
        if m["name"] not in self.materials:
            self.materials[m["name"]] = len(self.g["materials"])
            self.g["materials"].append(m)
        return self.materials[m["name"]]

    def accessor(self, data, kind, component):
        self.blob.extend(b"\0" * (-len(self.blob) % 4))
        raw = data.tobytes()
        self.g["bufferViews"].append({"buffer": 0, "byteOffset": len(self.blob), "byteLength": len(raw)})
        self.blob.extend(raw)
        a = {"bufferView": len(self.g["bufferViews"]) - 1, "componentType": component, "count": len(data), "type": kind}
        if kind == "VEC3":
            a["min"], a["max"] = [float(v) for v in data.min(0)], [float(v) for v in data.max(0)]
        self.g["accessors"].append(a)
        return len(self.g["accessors"]) - 1

    def node(self, name, parent=None, extras=None, mesh=None):
        n = {"name": name}
        if extras:
            n["extras"] = extras
        if mesh is not None:
            n["mesh"] = mesh
        self.g["nodes"].append(n)
        i = len(self.g["nodes"]) - 1
        if parent is None:
            self.g["scenes"][0]["nodes"].append(i)
        else:
            self.g["nodes"][parent].setdefault("children", []).append(i)
        return i

    def mesh(self, name, prims):
        """`prims`: (points, mode, material)."""
        out = []
        for points, mode, mat in prims:
            points = np.asarray(points, "<f4").reshape(-1, 3)
            out.append({"attributes": {"POSITION": self.accessor(points, "VEC3", 5126)},
                        "indices": self.accessor(np.arange(len(points), dtype="<u4"), "SCALAR", 5125),
                        "mode": mode, "material": self.material(mat)})
        self.g["meshes"].append({"name": name, "primitives": out})
        return len(self.g["meshes"]) - 1

    def write(self, path):
        self.g["buffers"] = [{"byteLength": len(self.blob) + (-len(self.blob) % 4)}]
        glbio.write(path, self.g, bytes(self.blob))


def array(g, b, i):
    a = g["accessors"][i]
    v = g["bufferViews"][a["bufferView"]]
    t = {5126: "<f4", 5123: "<u2", 5125: "<u4", 5121: "u1"}[a["componentType"]]
    n = {"SCALAR": 1, "VEC3": 3}[a["type"]]
    at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
    return np.frombuffer(b, t, a["count"] * n, at).reshape(-1, n)


def pieces(g, b, root, lod):
    """The primitives of detail level `lod` of a model: (points, mode, material, at night only)."""
    top = next(n for n in g["nodes"] if n["name"] == root)
    level = next(c for c in top["children"] if g["nodes"][c]["name"] == f"{root}_lod{lod}")
    out = []

    def walk(i, night):
        n = g["nodes"][i]
        night = night or "s10v1" in n["name"]
        if "mesh" in n:
            for p in g["meshes"][n["mesh"]]["primitives"]:
                pts = array(g, b, p["attributes"]["POSITION"])
                if "indices" in p:
                    pts = pts[array(g, b, p["indices"]).ravel()]
                out.append((np.array(pts, float), p.get("mode", 4), g["materials"][p["material"]], night))
        for c in n.get("children", []):
            walk(c, night)

    walk(level, False)
    return out


def add(out, parent, name, prims):
    """Triangles in one mesh, the lines and dots a node each (their colour is in its name)."""
    tris = [(p, 4, m) for p, mode, m in prims if mode == 4]
    top = out.node(name, parent, mesh=out.mesh(name, tris) if tris else None)
    for mode, word in ((1, "lines"), (0, "dots")):
        by = {}
        for p, md, m in prims:
            if md == mode:
                by.setdefault(m["name"], (m, []))[1].append(p)
        for c, (m, ps) in by.items():
            n = f"{name}_{word}_{c}"
            out.node(n, top, mesh=out.mesh(n, [(np.concatenate(ps), mode, m)]))
    return top


def burnt(g, prims):
    """Every face in one of the burnt paints."""
    mats = [next(m for m in g["materials"] if m["name"] == "pal_239")]
    mats += [dict(mats[0], name=n) for n in BURNT[:-1]]
    return [(p, mode, mats[k % len(mats)]) for k, (p, mode, m) in enumerate(prims) if mode == 4]


def foam(length, beam, material):
    """A ship's wake under way: the bow wave's two arms spreading back from the stem, the churned
    trail behind the stern."""
    out = []

    def quad(*corners):
        a, b, c, d = [np.array([x, WAKE_HEIGHT, z], np.float32) * K for x, z in corners]
        # (Seen from above.)
        n = np.cross(b - a, c - a)[1]
        tris = [a, b, c, a, c, d] if n > 0 else [a, c, b, a, d, c]
        out.append((np.array(tris, np.float32), 4, material))

    bow, stern, half = -length / 2, length / 2, beam / 2
    for side in (-1, 1):
        # Along the hull's shoulder, then away from it, thinning out.
        at = lambda t: (side * (half * min(1.0, 0.15 + t * 4) + 0.11 * length * t), bow + (0.04 + t) * length)
        for t0, t1, w0, w1 in ((0.0, 0.1, 0.4, 1.0), (0.1, 0.35, 1.0, 0.7), (0.35, 0.75, 0.7, 0.0)):
            (x0, z0), (x1, z1) = at(t0), at(t1)
            out0, out1 = (0.12 * beam * w * side for w in (w0, w1))
            quad((x0, z0), (x0 + out0, z0), (x1 + out1, z1), (x1, z1))
    # The trail: a sheet of foam that opens behind the stern into two streaks.
    end = stern + 0.16 * length
    quad((-0.42 * beam, stern - 0.03 * length), (0.42 * beam, stern - 0.03 * length), (0.46 * beam, end), (-0.46 * beam, end))
    for side in (-1, 1):
        for x0, x1, z1 in ((0.2, 0.46, 0.75), (0.0, 0.12, 0.35)):
            tip = side * (x0 + x1) * 0.62 * beam
            far = stern + z1 * length
            quad((side * x0 * beam, end), (side * x1 * beam, end), (tip + side * 0.02 * beam, far), (tip, far))
    return out


def ship(out, index, file, number, bow, length, metres):
    g, b = glbio.read(os.path.join(MODELS, f"{file}.glb"))
    a = math.radians(bow)
    k = metres / length * K
    # The bow turned to the north (glTF: x east, y up, z south).
    turn = np.array([[math.cos(a), 0, math.sin(a)], [0, 1, 0], [-math.sin(a), 0, math.cos(a)]]) * k
    prims = [(p @ turn.T, mode, m, night) for p, mode, m, night in pieces(g, b, f"{file}_{number:03}", 0)]
    hull = [(p, mode, m) for p, mode, m, night in prims if m["name"] != WAKE and not night]
    lights = [(p, mode, m) for p, mode, m, night in prims if night]
    solid = np.concatenate([p for p, mode, _ in hull if mode == 4])
    lo, hi = solid.min(0), solid.max(0)
    print(f"placed_{index:03} {file}_{number:03}: beam {(hi[0] - lo[0]) / K:.1f} length {(hi[2] - lo[2]) / K:.1f} "
          f"height {hi[1] / K:.1f} m, z {lo[2] / K:.1f}..{hi[2] / K:.1f}")
    name = f"placed_{index:03}"
    root = out.node(name, extras={"attr": 1, "lod_dists": [MAX_DIST]})
    lod = out.node(f"{name}_lod0", root, {"max_dist": MAX_DIST, "radius": int(length / 2 * k * RADIUS)})
    afloat = add(out, lod, f"{name}_lod0_s1v0", hull)
    under_way = out.node(f"{name}_lod0_s{WAKE_SLOT}v1", afloat)
    beam = (hi[0] - lo[0]) / K
    add(out, under_way, f"{name}_lod0_wake", foam(metres, beam, dict(hull[0][2], name=FOAM)))
    if lights:
        night = out.node(f"{name}_lod0_s10v1", afloat)
        add(out, night, f"{name}_lod0_night", lights)
    # Sunk: burnt, heeled over, down by the stern, its decks awash.
    heel, trim = math.radians(14.0), math.radians(1.5)
    rz = np.array([[math.cos(heel), -math.sin(heel), 0], [math.sin(heel), math.cos(heel), 0], [0, 0, 1]])
    rx = np.array([[1, 0, 0], [0, math.cos(trim), -math.sin(trim)], [0, math.sin(trim), math.cos(trim)]])
    down = np.array([0, -0.022 * metres * K, 0])
    add(out, lod, f"{name}_lod0_s1v1", [(p @ (rx @ rz).T + down, mode, m) for p, mode, m in burnt(g, hull)])


def farp(out, index):
    file, number, unit = FARP
    g, b = glbio.read(os.path.join(MODELS, f"{file}.glb"))
    k = unit * K
    name = f"placed_{index:03}"
    dists = [int(2500 * k), MAX_DIST]
    root = out.node(name, extras={"attr": 1, "lod_dists": dists})
    for lod, dist in enumerate(dists):
        prims = [(p * k, mode, m) for p, mode, m, _ in pieces(g, b, f"{file}_{number:03}", lod)]
        top = out.node(f"{name}_lod{lod}", root, {"max_dist": dist, "radius": int(160 * K)})
        add(out, top, f"{name}_lod{lod}_s1v0", prims)
        add(out, top, f"{name}_lod{lod}_s1v1", burnt(g, prims))


def main():
    out = Out()
    for i, s in enumerate(SHIPS):
        ship(out, i, *s)
    farp(out, len(SHIPS))
    out.write(sys.argv[1])


if __name__ == "__main__":
    main()
