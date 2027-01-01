"""Paint the rescue uniform's UV atlas in Blender. Pixel coordinates start at the bottom."""
import bpy
import numpy as np


def material():
    size = 1024
    rng = np.random.default_rng(89)
    y, x = np.indices((size, size), dtype=np.float32)

    def noise(w, h):
        # Bilinear value noise. Stretch the islands along the fabric's weft.
        grid = rng.normal(size=(size//h+2, size//w+2))
        u, v = x / w, y / h
        i, j = u.astype(int), v.astype(int)
        a, b = u-i, v-j
        return ((grid[j, i]*(1-a) + grid[j, i+1]*a)*(1-b)
                + (grid[j+1, i]*(1-a) + grid[j+1, i+1]*a)*b)

    base = noise(63, 53)
    islands = noise(28, 17) + .66*noise(13, 9) + .37*noise(6, 4) + .16*noise(3, 2)
    flecks = noise(12, 6) + .7*noise(5, 3) + .36*noise(2, 2)
    green = np.array([103, 107, 67])
    tan = np.array([180, 161, 121])
    fabric = np.where((base + islands*.48 > .12)[:, :, None], green, tan).astype(float)
    fabric[islands > .84] = (133, 139, 85)
    fabric[islands < -.85] = (111, 84, 61)
    fabric[flecks > 1.65] = (221, 207, 165)
    fabric[flecks < -1.67] = (67, 55, 39)
    fabric += (base * 7)[:, :, None]
    pixels = fabric.copy()

    def panel(cx, cy, w, h, color, bevel=0, opacity=1):
        box = np.s_[max(0, cy-h//2):cy+h//2+1, max(0, cx-w//2):cx+w//2+1]
        region = pixels[box]
        inside = abs(x[box]-cx) + abs(y[box]-cy) <= (w+h)/2 - bevel
        region[inside] *= 1-opacity
        region[inside] += opacity*np.array(color)

    def seam(cx, cy, w):
        panel(cx, cy, w, 2, (54, 44, 32), opacity=.68)
        panel(cx, cy+2, w, 1, (224, 206, 164), opacity=.75)

    # Trouser islands: 384 x 480 each. Pockets fold over the outside seam.
    for i in range(2):
        u = 192 + i*384
        p = u + (94 if i else -94)
        panel(p, 304, 108, 121, (39, 31, 25), 9, .74)
        panel(p, 309, 101, 114, (143, 125, 97), 7)
        pixels[256:366, p-46:p+46] = fabric[42:152, p-46:p+46]*.93
        for sign in (-1, 1):
            panel(p+sign*18, 296, 5, 79, (61, 43, 30), opacity=.58)
            panel(p+sign*15, 296, 2, 79, (224, 210, 170), opacity=.57)
        panel(p, 348, 104, 35, (55, 43, 31), 6, .75)
        pixels[337:367, p-49:p+49] = fabric[11:41, p-49:p+49]
        seam(p, 340, 94)
        for t in (116, 244):
            seam(u, t, 100)
        # Recessed knee protector, stitched border and inset ribs.
        panel(u, 187, 98, 115, (63, 53, 38), 22, .82)
        panel(u, 188, 92, 110, (156, 140, 103), 21, .77)
        panel(u, 187, 79, 98, (76, 64, 46), 21)
        panel(u, 190, 73, 91, (155, 134, 97), 19)
        panel(u, 195, 65, 75, (177, 154, 111), 16)
        for dy in (-24, -10, 4):
            seam(u, 187+dy, 49-abs(dy)//2)

    # Plate carrier, rows of webbing and adjustable shoulder straps.
    pixels[480:800, :620] = pixels[480:800, :620]*.21 + (103, 83, 55)
    for u in (0, 310, 620):
        panel(u, 620, 221, 257, (61, 49, 33), 28)
        panel(u, 623, 213, 250, (128, 113, 78), 25)
        for v in range(520, 706, 24):
            panel(u, v, 198, 20, (76, 61, 40))
            for k in range(-3, 4):
                panel(u+28*k, v+2, 26, 15, (154, 132, 92))
            seam(u, v+8, 193)
        for sign in (-1, 1):
            t = u+sign*68
            panel(t, 726, 45, 136, (65, 51, 35))
            panel(t, 726, 39, 136, (166, 143, 100))
            panel(t, 710, 46, 26, (46, 41, 31), 4)
            panel(t, 711, 34, 13, (138, 116, 81))
        panel(u, 713, 79, 27, (74, 62, 44), 3)
        panel(u, 715, 72, 20, (174, 151, 110))
    # Keep the wrapped webbing off the adjacent jacket island.
    pixels[480:800, 620:] = fabric[480:800, 620:]
    # Helmet band and edge tape.
    panel(200, 886, 400, 46, (62, 53, 42))
    panel(200, 816, 400, 12, (89, 73, 52))
    # Boots with a leather tongue and crossed laces.
    panel(575, 912, 350, 224, (128, 100, 72))
    panel(575, 940, 80, 146, (85, 66, 45))
    for k in range(5):
        v = 892+k*24
        for s in (-1, 1):
            panel(575+s*36, v, 9, 12, (51, 43, 32), 3)
            for dx in range(-35, 36):
                pixels[v+int(s*dx*.32):v+int(s*dx*.32)+5, 575+dx] = (190, 165, 121)
    # Pouch flap, retaining tab and snap on a single front quad.
    panel(852, 912, 198, 222, (83, 63, 42))
    panel(852, 913, 174, 202, (143, 119, 82), 10)
    panel(852, 963, 181, 91, (64, 48, 34), 13)
    panel(852, 970, 177, 87, (167, 141, 98), 13)
    seam(852, 939, 149)
    panel(852, 918, 52, 121, (88, 72, 46))
    panel(852, 923, 43, 114, (131, 109, 72))
    panel(852, 893, 28, 27, (55, 47, 36), 8)
    panel(852, 896, 21, 20, (100, 94, 70), 7)
    # Fixed weave and a small range of shades keep the PNG compact.
    pixels = np.round(pixels/5)*5
    pixels[::2, ::2] += 4
    pixels[1::2, 1::2] += 4
    # Plain swatches, addressed by index for the small solid-colour details.
    for i, rgb in enumerate(SWATCHES):
        pixels[800+i*12:812+i*12, 964:] = rgb
    rgba = np.ones((size, size, 4), dtype=np.float32)
    rgba[:, :, :3] = np.clip(pixels / 255, 0, 1)
    image = bpy.data.images.new("Lynx field uniform", size, size, alpha=False)
    image.pixels.foreach_set(rgba.ravel())
    image.pack()
    mat = bpy.data.materials.new("pal_170")
    mat.use_nodes = True
    tree = mat.node_tree
    tex = tree.nodes.new("ShaderNodeTexImage")
    tex.image = image
    tex.location = (-410, 260)
    shader = tree.nodes.get("Principled BSDF")
    shader.inputs["Roughness"].default_value = .88
    tree.links.new(tex.outputs["Color"], shader.inputs["Base Color"])
    return mat


SWATCHES = [
    (72, 66, 48), (108, 92, 65), (152, 126, 87), (94, 79, 54),
    (63, 54, 41), (36, 34, 28), (180, 153, 111), (51, 68, 66),
    (241, 98, 29), (202, 144, 106), (116, 85, 66), (195, 210, 189),
    (60, 44, 34), (18, 21, 19), (100, 86, 62), (165, 128, 92),
]
