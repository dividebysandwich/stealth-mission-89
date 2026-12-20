"""Declares which ground layer a model's runway surfaces and markings belong to, in its glTF.

The game draws the coplanar ground surfaces in a fixed layer order (src/scenery/projection.rs).
A tile object that is a runway says so in the `ground` entry of its node extras:

  - the object's root node (the one without `_lodN`): `{"ground": {"runway": [238, 239]}}`, the
    palette colours of its asphalt and tyre marks, which are drawn in the runway layer;
  - each marking node (`_s11v0` day, `_s11v1` night, of the two finest levels; its children
    inherit it): `{"ground": {"layer": "runway_paint"}}`, drawn in the runway marking layer.

tools/models/runway_marks.py writes them when it redraws a runway. tools/models/export.sh and
tools/models/carrier.py run this script on every glb they write, so an export from a master
made before still has them; tools/theater/assemble.py copies them from Central Europe's glb.
It finds the nodes by the names runway_marks.py gives:

    python tools/models/ground_extras.py [file.glb ...]     (default: assets/models/*.glb)

It changes only the files that need it, and is safe to run twice.
"""

import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import glbio  # noqa: E402

# The runway's asphalt and its tyre marks (runway_marks.py ASPHALT, the converter's marks).
RUNWAY_COLOURS = [238, 239]


def is_paint(name):
    """A marking node or one of its palette children: the day `s11v0` and night `s11v1` layers of
    the two finest levels."""
    return bool(re.search(r"_s11v[01](_|$)", name)) and ("_lod0_" in name or "_lod1_" in name)


def is_runway_root(name):
    return bool(re.fullmatch(r".*_[0-9]+", name)) and "_lod" not in name


def declare(g):
    """Adds the declarations to the glTF dict `g`; the number of nodes changed."""
    nodes = g["nodes"]
    parent = {c: i for i, n in enumerate(nodes) for c in n.get("children", [])}
    changed = 0

    def put(i, key, value):
        nonlocal changed
        extras = nodes[i].setdefault("extras", {})
        ground = extras.setdefault("ground", {})
        if ground.get(key) != value:
            ground[key] = value
            changed += 1

    for i, n in enumerate(nodes):
        name = n.get("name", "")
        if name.endswith("_s11v0") and "_lod0_" in name:
            # The object this finest-level marking node belongs to.
            j = i
            while j in parent and not is_runway_root(nodes[j].get("name", "")):
                j = parent[j]
            if is_runway_root(nodes[j].get("name", "")):
                put(j, "runway", RUNWAY_COLOURS)
        # The topmost marking node: its children (palette colours, `_body`) inherit the layer.
        if is_paint(name) and not (i in parent and is_paint(nodes[parent[i]].get("name", ""))):
            put(i, "layer", "runway_paint")
    return changed


def main(paths):
    for path in paths:
        g, binary = glbio.read(path)
        n = declare(g)
        if n:
            glbio.write(path, g, binary)
        print("%-40s %d changed" % (os.path.basename(path), n))


if __name__ == "__main__":
    args = sys.argv[1:] or sorted(glob.glob(os.path.join(HERE, "..", "..", "assets", "models", "*.glb")))
    main(args)
