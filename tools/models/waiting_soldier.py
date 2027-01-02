"""Shared mesh, rig and game export for the three Blender waiting poses.

    blender -b --factory-startup --python-exit-code 1 --python tools/models/waiting-soldier-1.py

The editable master is in metres, +Y forward. The game uses aircraft units and
the articulated parts and pose conventions of air_defence.py. See export_game.
"""

import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Euler, Quaternion, Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))

import waiting_soldier_uniform
from air_defence import K
from mklib import Geo, block, frustum, tube

CLOTH, VEST, CANVAS, WEB, DARK, RUBBER, METAL, LENS = range(8)
ORANGE, SKIN, BEARD, GLINT, _BROW, _BLACK, GLOVE, SOLE = range(8, 16)
FPS = 24
END = 8 * FPS
FABRIC = (628, 490, 1014, 791)
MATERIAL = None


def profile(rows, paint, n=8, power=2.4, bands=None, patch=None):
    """Loft horizontal sections. Wrap a fabric island with its seam at the back."""
    rings = []
    for z, x, y, w, d in rows:
        ring = []
        for i in range(n):
            a = (i + 0.5) * math.tau / n
            def signed(v):
                return math.copysign(abs(v) ** (2 / power), v)
            ring.append((x + w * signed(math.cos(a)), y + d * signed(math.sin(a)), z))
        rings.append(ring)
    geo = tube(rings, paint, paints=bands)
    if patch:
        x0, y0, x1, y1 = patch
        for i, (pts, col) in enumerate(geo.faces[:-2]):
            if col != paint:
                continue
            j, k = divmod(i, n)
            s = ((k+.5)/n + .25) % 1
            if s+1/n > 1:
                s = 0
            uv = []
            for p in pts:
                row = j if abs(p.z - rows[j][0]) < 1e-5 else j+1
                u = s if (p - Vector(rings[row][k])).length < 1e-5 else s+1/n
                v = (p.z - rows[0][0]) / (rows[-1][0] - rows[0][0])
                uv.append((x0 + u*(x1-x0), y0 + v*(y1-y0)))
            geo.faces[i] = (pts, uv)
    return geo


def pad(x, y, z, w, d, h, paint):
    return block(x-w/2, x+w/2, y-d/2, y+d/2, z-h/2, z+h/2, paint)


def boot():
    return profile([(0, 0, .045, .078, .158), (.031, 0, .045, .08, .159),
                 (.086, 0, .047, .076, .152), (.132, 0, -.006, .068, .088),
                 (.216, 0, -.01, .072, .077)],
                SOLE, power=4, bands=[DARK, SOLE, SOLE, SOLE], patch=(405, 804, 745, 1018))


def leg(side):
    x, y = side * .17, -.075 * side
    g = boot().rotated_z(-side * .23).scaled(1, (x, y, 0))
    kx, ky = .147 * side, y * .7 + .05
    start = 0 if side > 0 else 384
    g.add(profile([(.19, x, y, .069, .074), (.232, x, y, .094, .102),
                   (.27, x, y, .081, .088), (.378, x, y, .095, .099),
                   (.472, kx, ky, .087, .096), (.535, kx, ky, .096, .105),
                   (.57, kx, ky, .086, .091), (.73, .13*side, y*.38, .112, .129),
                   (.89, .106*side, 0, .118, .14), (.955, .095*side, 0, .096, .106)],
                  CLOTH, patch=(start+4, 4, start+380, 476)))
    return g


def pelvis():
    g = Geo()
    g.add(profile([(.841, 0, 0, .165, .11), (.905, 0, 0, .217, .137),
                   (.99, 0, 0, .193, .122)], CLOTH, power=3, patch=(630, 510, 1010, 615)))
    g.add(profile([(.938, 0, 0, .221, .15), (1.014, 0, 0, .205, .14)], DARK, power=3))
    g.add(pad(0, .144, .975, .096, .022, .057, METAL))
    g.add(block(-.035, .035, .153, .158, .962, .988, RUBBER))
    return g


def lower_body():
    return leg(1).add(leg(-1)).add(pelvis())


def bent_leg(side, shoe, stations):
    """Sweep trouser rings along a flexed leg, retaining the UVs at each joint.

    Each station gives the centre in metres and the local pitch in degrees.
    Rotating the knee rings progressively carries the knee patch around the bend.
    """
    rings = [(.19, .069, .074), (.232, .094, .102), (.27, .081, .088),
             (.378, .095, .099), (.46, .089, .096), (.535, .096, .105),
             (.61, .095, .105), (.73, .11, .129), (.89, .118, .14), (.955, .096, .106)]
    start = 0 if side > 0 else 384
    cloth = profile([(z, 0, 0, w, d) for z, w, d in rings], CLOTH,
                    patch=(start+4, 4, start+380, 476))
    frames = {round(z, 3): (Vector((x, y, h)), Quaternion((1, 0, 0), math.radians(a)))
              for (z, _, _), (x, y, h, a) in zip(rings, stations, strict=True)}

    def bend(p):
        origin, rot = frames[round(p.z, 3)]
        return origin + rot @ Vector((p.x, p.y, 0))

    return shoe.add(cloth.transformed(bend))


def jacket():
    g = profile([(.981, 0, 0, .182, .116), (1.145, 0, 0, .175, .115),
                 (1.355, 0, .01, .21, .134), (1.428, 0, .004, .204, .111),
                 (1.494, 0, .003, .099, .091)], CLOTH, power=3, patch=FABRIC)
    g.add(profile([(1.008, 0, 0, .197, .139), (1.23, 0, 0, .204, .15),
                   (1.365, 0, .01, .2, .15), (1.432, 0, .01, .173, .125),
                   (1.476, 0, 0, .14, .086)], VEST, power=3.5, patch=(4, 486, 616, 795)))
    g.add(profile([(1.433, 0, .015, .116, .099), (1.518, 0, .015, .098, .091)],
                  CANVAS, patch=(630, 686, 1000, 745)))
    g.add(frustum((0, .02, 1.48), (0, .028, 1.604), .067, .069, DARK, n=6))
    for x in (-.116, 0, .116):
        # Only the pouch body projects. Seams, tab, flap and snap share one UV patch.
        pouch = pad(0, 0, 0, .11, .073, .16, WEB)
        for i, (pts, _) in enumerate(pouch.faces):
            if all(p.y > 0 for p in pts):
                pouch.faces[i] = (pts, [(852+p.x*1660, 912+p.z*1270) for p in pts])
        g.add(pouch.rotated_z(-1.7*x).scaled(1, (x, .177-abs(x)*.16, 1.121)))
    return g


def head():
    # Coordinates relative to the neck pivot. Cut back below the cheekbones.
    g = profile([(.012, 0, .051, .046, .05), (.044, 0, .025, .078, .086),
                 (.086, 0, .019, .089, .095), (.11, 0, .013, .091, .093),
                 (.158, 0, .012, .092, .101), (.22, 0, .002, .083, .085)],
                SKIN, n=8, bands=[BEARD, SKIN, SKIN, SKIN, SKIN])
    g.add(profile([(.078, 0, .108, .018, .013), (.09, 0, .12, .016, .019),
                   (.131, 0, .097, .009, .011)], SKIN, n=6))
    g.add(block(-.027, .027, .106, .114, .054, .06, DARK))
    for s in (-1, 1):
        g.add(pad(.037*s, .098, .118, .046, .014, .012, RUBBER))
        g.add(frustum((s*.014, .108, .135), (s*.062, .09, .14), .009, .006, DARK, n=5))
        g.add(frustum((s*.088, .033, .126), (s*.065, .065, .033), .012, .012, VEST, n=4))
        g.add(frustum((s*.065, .065, .033), (s*.022, .093, .015), .012, .013, DARK, n=4))
        g.add(pad(s*.097, .001, .117, .045, .091, .113, DARK))
        g.add(pad(s*.12, .001, .117, .022, .065, .079, VEST))
    # Helmet with low nape guard, elastic band and dust goggles pushed up.
    g.add(profile([(.153, 0, -.005, .137, .15), (.188, 0, -.01, .133, .143),
                   (.239, 0, -.011, .121, .132), (.274, 0, -.013, .088, .105),
                   (.296, 0, -.016, .019, .025)], CLOTH, n=12, patch=(5, 808, 395, 1019)))
    g.add(profile([(.103, 0, -.07, .115, .078), (.181, 0, -.062, .136, .09)], VEST, n=6))
    g.add(pad(0, .133, .207, .047, .029, .035, RUBBER))
    for s in (-1, 1):
        lens = pad(0, 0, 0, .106, .05, .075, RUBBER)
        lens.add(pad(0, .024, 0, .092, .022, .058, LENS))
        lens.add(block(-.036, .029, .035, .036, .012, .017, GLINT))
        g.add(lens.rotated_z(-s*.41).scaled(1, (s*.055, .115, .209)))
    g.add(frustum((-.112, .008, .1), (-.086, .124, .056), .005, .005, RUBBER, n=4))
    g.add(pad(-.072, .124, .056, .049, .022, .024, DARK))
    return g


def left_arm():
    # The free hand rests on the webbing. The upper arm slopes away from the neck.
    g = profile([(1.105, -.285, .068, .051, .059), (1.16, -.281, .052, .07, .073),
                 (1.353, -.235, 0, .077, .083), (1.427, -.21, 0, .071, .078),
                 (1.463, -.191, 0, .038, .046)], CLOTH, patch=(775, 214, 1016, 472))
    g.add(frustum((-.253, .021, 1.274), (-.239, .005, 1.338), .085, .087, ORANGE))
    sleeve = profile([(0, 0, 0, .072, .071), (.13, 0, 0, .074, .076),
                      (.231, 0, 0, .057, .059), (.26, 0, 0, .052, .052)],
                     CLOTH, patch=(775, 5, 1016, 200), bands=[CLOTH, CLOTH, WEB])
    elbow = Vector((-.28, .05, 1.132))
    rot = Vector((0, 0, 1)).rotation_difference(Vector((-.21, .222, 1.29))-elbow)
    g.add(sleeve.transformed(lambda p: rot @ p + elbow))
    g.add(frustum((-.21, .215, 1.287), (-.136, .144, 1.369), .048, .042, GLOVE, n=6))
    for i in range(4):
        g.add(pad(-.15+i*.02, .144, 1.384-i*.011, .019, .042, .056, DARK))
    g.add(frustum((-.176, .208, 1.323), (-.122, .202, 1.35), .021, .016, DARK, n=5))
    return g


def upper_arm(n, armband):
    bands = [CLOTH]*7
    if armband:
        bands[3] = ORANGE
    return profile([(-.358, 0, 0, .032, .036), (-.319, 0, 0, .064, .068),
                    (-.28, 0, 0, .071, .073), (-.196, 0, 0, .076, .078),
                    (-.072, 0, 0, .079, .083), (0, 0, 0, .07, .076),
                    (.044, 0, 0, .048, .057), (.061, 0, 0, .022, .025)],
                   CLOTH, n=n, bands=bands, patch=(778, 7, 1018, 278))


def forearm(n):
    return profile([(-.294, 0, 0, .041, .04), (-.259, 0, 0, .054, .05),
                    (-.215, 0, 0, .057, .055), (-.199, 0, 0, .063, .062),
                    (-.148, 0, 0, .064, .066), (-.101, 0, 0, .073, .072),
                    (-.065, 0, 0, .071, .073), (0, 0, 0, .065, .065),
                    (.047, 0, 0, .047, .041)], CLOTH, n=n, patch=(775, 237, 1016, 467),
                   bands=[DARK, WEB, CANVAS, CLOTH, CLOTH, CLOTH, CLOTH, CLOTH])


def glove(n):
    # Local -X points to the fingertips, -Z is the palm and -Y is the thumb.
    g = frustum((.025, 0, 0), (-.034, 0, 0), .043, .037, DARK, n=n)
    g.add(frustum((-.017, 0, 0), (-.104, 0, 0), .037, .051, GLOVE, n=8,
                  r0b=.026, r1b=.022))
    g.add(pad(-.069, 0, .023, .06, .074, .011, WEB))
    for i, length in enumerate((.072, .085, .078, .062)):
        y = -.035 + i*.023
        g.add(frustum((-.096, y, .002), (-.096-length, y+.005, -.006), .015, .011,
                      DARK, n=n))
    g.add(frustum((-.028, -.033, -.003), (-.095, -.056, -.02), .022, .015, DARK, n=n))
    return g


def uniform_mesh(name, geo):
    mesh = bpy.data.meshes.new(name)
    verts, faces, uv = [], [], []
    for pts, paint in geo.faces:
        faces.append(list(range(len(verts), len(verts)+len(pts))))
        verts.extend(pts)
        if isinstance(paint, int):
            uv.extend([(990, 806+12*paint)]*len(pts))
        else:
            uv.extend(paint)
    mesh.from_pydata(verts, [], faces)
    mesh.materials.append(MATERIAL)
    layer = mesh.uv_layers.new()
    for loop, (u, v) in zip(layer.data, uv):
        loop.uv = (u/1024, v/1024)
    return mesh


def object_at(name, geo=None, parent=None, loc=(0, 0, 0)):
    mesh = uniform_mesh(name, geo) if geo else None
    if mesh:
        # Keep each piece editable as a solid with shared edges.
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-6)
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
    ob = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(ob)
    ob.parent = parent
    ob.location = loc
    ob.rotation_mode = 'QUATERNION'
    ob.empty_display_size = .06
    return ob


def ease(t):
    t = min(1, max(0, t))
    return t*t*(3-2*t)


def curve(frame, keys):
    for (a, v), (b, w) in zip(keys, keys[1:]):
        if frame <= b:
            return v + (w-v) * ease((frame-a)/(b-a))
    return keys[-1][1]


HIP = Vector((0, 0, .98))
NECK = Vector((0, .022, 1.53))
SHOULDER = Vector((.209, 0, 1.405))
UPPER, LOWER = .319, .279
DOWN = Vector((0, 0, -1))


def solve_arm(wrist, pole, palm, straighten=0):
    """Two rigid links. The pole steers the elbow and palm gives the glove attitude."""
    delta = wrist - SHOULDER
    d = delta.length
    assert abs(UPPER-LOWER) < d < UPPER+LOWER
    axis = delta.normalized()
    outward = (pole - axis * pole.dot(axis)).normalized()
    along = (UPPER**2 - LOWER**2 + d**2) / (2*d)
    elbow = SHOULDER + axis*along + outward*math.sqrt(UPPER**2-along**2)
    upper = DOWN.rotation_difference(elbow-SHOULDER)
    # Use forward as the reference to avoid a twist as the forearm points up.
    forward = Vector((0, 1, 0))
    lower = forward.rotation_difference(wrist-elbow) @ DOWN.rotation_difference(forward)
    if straighten:
        # Keep the fingers closer to the forearm without changing the elbow path.
        align = (palm @ Vector((-1, 0, 0))).rotation_difference(wrist-elbow)
        palm = Quaternion().slerp(align, straighten) @ palm
    return upper, upper.inverted() @ lower, lower.inverted() @ palm


def solve_left_arm(wrist, pole, palm, straighten=0):
    """Specify targets in the same outward-facing coordinates as the right arm."""
    return tuple(Quaternion((q.w, q.x, -q.y, -q.z))
                 for q in solve_arm(wrist, pole, palm, straighten))


def hail(f):
    """An arm raised high, waving at someone far off, with a pause to see if they noticed.

    Gives the wrist, elbow pole and palm for solve_arm or solve_left_arm.
    """
    reach = curve(f, [(0, 1), (100, 1), (118, .1), (140, .1), (160, 1), (END, 1)])
    swing = reach * math.sin(math.tau*f/24)
    wrist = Vector((.455 + .11*swing, .275, 1.78 - .025*swing*swing))
    palm = (Quaternion((0, 1, 0), .4*swing) @ Quaternion((0, 0, 1), -math.pi/2)
            @ Quaternion((0, 1, 0), math.pi/2))
    return wrist, Vector((1, .6, -.6)), palm


def arm_links(side, compact):
    # Use fewer radial segments when both arms articulate, keeping the 2k budget.
    left = side == 'L'
    n = 6 if compact else 8
    shoulder = Vector((-SHOULDER.x, SHOULDER.y, SHOULDER.z)) if left else SHOULDER
    hand = glove(4 if compact else 6)
    return [('Sleeve.'+side, shoulder-HIP, upper_arm(n, left)),
            ('Forearm.'+side, UPPER*DOWN, forearm(n)),
            ('Glove.'+side, LOWER*DOWN, hand.mirrored() if left else hand)]


def build_master(pose, markers, legs_geo, torso_geo, hip, lean):
    scene = bpy.context.scene
    scene.render.fps = FPS
    scene.frame_start, scene.frame_end = 1, END
    for frame, label in markers:
        scene.timeline_markers.new(label, frame=frame)
    legs = object_at("Soldier", legs_geo)
    if lean:
        waist = object_at("Bend", None, legs, hip)
        torso = object_at("Field jacket", torso_geo, waist)
    else:
        waist = torso = object_at("Field jacket", torso_geo, legs, hip)
    neck = object_at("Look", None, torso, NECK-HIP)
    face = object_at("Helmet", head(), neck)
    parts = [waist, neck, face]
    for side in ('R', 'L') if lean else ('R',):
        if side == 'L':
            parts.append(torso)
        parent = torso
        for name, offset, geo in arm_links(side, lean):
            parent = object_at(name, geo, parent, offset)
            parts.append(parent)
    for f in range(END+1):
        turn, look, pitch, *arms = pose(f)
        rotations = [Quaternion((1, 0, 0) if lean else (0, 0, 1), turn),
                     Quaternion((0, 0, 1), look), Quaternion((1, 0, 0), pitch), *arms]
        if lean:
            rotations[6] = Quaternion((0, 1, 0), rotations[6])
        for ob, rot in zip(parts, rotations, strict=True):
            if ob.rotation_quaternion.dot(rot) < 0:
                rot.negate()
            ob.rotation_quaternion = rot
            ob.keyframe_insert("rotation_quaternion", frame=f+1)
    scene.frame_set(96)
    for area in bpy.context.screen.areas:
        if area.type == 'VIEW_3D':
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.shading.color_type = 'TEXTURE'
            space.region_3d.view_distance = 2.85
            space.region_3d.view_location = (0, 0, (hip.z+.85)/2)
            space.region_3d.view_rotation = Vector((-.3, -1, -.13)).to_track_quat('-Z', 'Y')
    return legs


def export_game(stem, pose, legs_geo, torso_geo, hip, lean):
    """Slots 20..31 drive the original rig, 0..9 the side bend and left arm.

    Blender Z, Y, X become game Y, -Z, X. Nest those pivots to reproduce each
    local XYZ Euler rotation, sampled from the master at the animation rate.
    """
    name = "rescue_001"
    root = object_at(name)
    root["attr"] = 1
    root["lod_dists"] = [4000]
    root["fps"] = FPS
    def sample(angles, arm):
        for rot in arm:
            x, y, z = rot.to_euler("XYZ")
            angles.extend([z, -y, x])
        return [round(-r * 65536 / math.tau + 32768) % 65536 - 32768 for r in angles]

    cycle, balance = [], []
    for f in range(END):
        turn, look, pitch, *arms = pose(f)
        cycle.append(sample([turn, look, pitch], arms[:3]))
        if lean:
            balance.append(sample([-arms[3]], arms[4:]))
    root["search_cycle"] = cycle
    if lean:
        root["balance_cycle"] = balance
    lod = object_at(name+"_lod0", legs_geo.scaled(K), root)
    lod["max_dist"] = 4000
    lod["radius"] = int(2*K)

    def pivot(i, parent, offset, geo=None, axis=0):
        part = object_at(name+"_part%d" % i, geo.scaled(K) if geo else None, parent, K*offset)
        part["state_slot"] = 19+i if i <= 12 else i-13
        part["axis"] = axis
        return part

    if lean:
        waist = pivot(1, lod, hip, axis=1)
        torso = pivot(13, waist, Vector(), torso_geo, axis=2)
    else:
        torso = pivot(1, lod, hip, torso_geo)
    neck = pivot(2, torso, NECK-HIP)
    pivot(3, neck, Vector(), head(), axis=1)
    for side in ('R', 'L') if lean else ('R',):
        parent = torso
        i = 4 if side == 'R' else 14
        for _, offset, geo in arm_links(side, lean):
            yaw = pivot(i, parent, offset)
            roll = pivot(i+1, yaw, Vector(), axis=2)
            parent = pivot(i+2, roll, Vector(), geo, axis=1)
            i += 3
    bpy.ops.object.select_all(action='DESELECT')
    for ob in [root, *root.children_recursive]:
        ob.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(ROOT / f"assets/models/{stem}.glb"), use_selection=True,
        export_format='GLB', export_extras=True, export_yup=True, export_texcoords=True,
        export_normals=True, export_animations=False,
    )


def build(number, pose, markers, legs=lower_body, hip=HIP, lean=False):
    """Generate an editable animation and its matching model-state cycle."""
    stem = f"waiting-soldier-{number}"
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    global MATERIAL
    MATERIAL = waiting_soldier_uniform.material()
    legs_geo = legs()
    torso_geo = jacket()
    if not lean:
        torso_geo.add(left_arm())
    torso_geo = torso_geo.scaled(1, -HIP)
    build_master(pose, markers, legs_geo, torso_geo, hip, lean)
    parts = [ob.data for ob in bpy.context.scene.objects if ob.type == 'MESH']
    assert sum(len(m.loop_triangles) for m in parts) <= 2000
    print("Triangles:", [(m.name, len(m.loop_triangles)) for m in parts],
          "Total:", sum(len(m.loop_triangles) for m in parts))
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT / f"assets-src/blend/{stem}.blend"), compress=True)
    export_game(stem, pose, legs_geo, torso_geo, hip, lean)
