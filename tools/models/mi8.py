"""The Mi-8MTV Hip (`drones_107`) with three detail levels, from "Mi-8MTV (USSR)" by 42manako
(CC BY-NC 4.0, https://skfb.ly/pLV7A), converted by tools/models/mi8_source.py into
assets-src/blend/mi8.blend: the body (each face's material `pal_NNN` names its paint role),
the five-blade main rotor about its hub, the three-blade tail rotor on the left of the pylon
about its hub, the body decimated for the far levels. Called by drones.py, which exports it with
the Gerans and the Hind into drones.glb.

The far levels' rotors are the procedural ones of heli.py at the source's sizes. The origin is
on the ground under the rotor hub, so the wheels touch at z 0. Built in metres and scaled to
aircraft units (K per metre). Model space: x right, y forward, z up.
"""

import os

import bpy
from mathutils import Vector

import heli
import mi24
from mklib import Geo

K = mi24.K
LOD_DISTS = mi24.LOD_DISTS
RED, GREEN = mi24.RED, mi24.GREEN
BLEND = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets-src", "blend", "mi8.blend")

# Paint roles (mi8_source.py) -> the Hind's paints: the camouflage's light and dark green, the
# grey underside, metal, dark and black parts, the glazing, the round windows, the red stars.
PAINTS = {236: mi24.BLADE, 164: mi24.GREEN_LIGHT, 170: mi24.GREEN_DARK, 241: mi24.BELLY, 232: mi24.METAL, 235: mi24.DARK,
          239: mi24.TYRE, 144: mi24.GLASS, 145: mi24.WINDOW, 147: RED}
ROTOR_CHORD, TAIL_CHORD = 0.52, 0.26

# Lights: navigation lights on the cabin's sides behind the cockpit, beacons on the tail boom
# and under the belly.
NAV = {RED: [(-1.20, 4.0, 2.5)], GREEN: [(1.20, 4.0, 2.5)]}
BEACONS = [(0.0, -6.0, 3.68), (0.0, 0.0, 0.90)]


def source():
    """The source objects' geometry {name: Geo} and the frame's hub, tail hub and radii."""
    names = ["mi8_body", "mi8_body_lod1", "mi8_body_lod2", "mi8_rotor", "mi8_tail_rotor", "mi8_frame"]
    with bpy.data.libraries.load(BLEND) as (src, dst):
        dst.objects = names
    geos, frame = {}, None
    for ob in dst.objects:
        if ob.type == "EMPTY":
            frame = (tuple(ob["hub"]), tuple(ob["tail_hub"]), ob["rotor_radius"], ob["tail_radius"])
            bpy.data.objects.remove(ob)
            continue
        me = ob.data
        mats = list(me.materials)
        g = Geo()
        for p in me.polygons:
            g.face([Vector(me.vertices[i].co) for i in p.vertices], PAINTS[int(mats[p.material_index].name[4:7])])
        geos[ob.name] = g
        bpy.data.objects.remove(ob)
        bpy.data.meshes.remove(me)
        for m in mats:
            if m.users == 0:
                bpy.data.materials.remove(m)
    return geos, frame


def levels():
    geos, (hub, tail_hub, radius, tail_radius) = source()
    out = []
    for level, dist in enumerate(LOD_DISTS):
        body = geos["mi8_body" if level == 0 else "mi8_body_lod%d" % level]
        if level == 0:
            main, tail = geos["mi8_rotor"], geos["mi8_tail_rotor"]
        else:
            main = heli.rotor(level, 5, radius, ROTOR_CHORD, mi24.BLADE, mi24.METAL, clockwise=True)
            tail = heli.tail_rotor(level, 3, tail_radius, TAIL_CHORD, mi24.BLADE, mi24.METAL)
        out.append((dist, body, main, tail, (0.0, 0.0, 0.0)))
    return out, hub, tail_hub


def build(name):
    root = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(root)
    root["attr"] = 0x83
    lv, hub, tail_hub = levels()
    heli.build_levels(root, lv, K, hub, tail_hub, (0.0, 0.0, 0.0), NAV, {RED: BEACONS})
    return root


def review_geo(datum=False):
    """Level 0 for a review: (body, main rotor, tail rotor, hub, tail hub) in metres."""
    lv, hub, tail_hub = levels()
    _, b, m, t, _ = lv[0]
    return b, m, t, hub, tail_hub


def review_build():
    return build("drones_107")
