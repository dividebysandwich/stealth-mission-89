# The cockpit builders' side of the analog instruments placed by reference: the layout JSON
# names the library model in a dial's place (`instrument`, src/cockpit3d/instruments.rs
# `model_for`); the builder puts an empty there instead of a bezel and an atlas disc, with the
# `instrument` and `atlas_face` extras, scaled so the model's dial is the face's size. The game
# spawns the library model's parts (assets/models/instruments.glb) under it.
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import instrument_spec as S  # noqa: E402


# Each instrument's largest dial (metres) its neighbours leave room for (`of_layout`), each
# instrument's face rectangle (layout mm) by key, the attitude indicator's and the HSI's keys
# where they are library instruments.
LIMITS = {}
RECTS = {}
SCREENS = {}
# Room left between two instruments' cases (mm).
CASE_GAP = 1.0


def screen_key(name):
    """The key of a library instrument in a screen's place (`adi`, `hsi`)."""
    return {"adi": "Screen(Adi)", "hsi": "Screen(Hsi)"}[name]


def of_layout(layout):
    """The faces' library models by face key (and the attitude indicator's and the HSI's, by
    `screen_key`). Notes how large each round one's dial may be: its case clear of its
    neighbours' (the layouts were spaced for thin bezels)."""
    faces = [f for f in layout["faces"] if f.get("instrument")]
    for name, model in layout.get("screen_instruments", {}).items():
        SCREENS[name] = screen_key(name)
        faces.append({"key": screen_key(name), "rect": layout["screens"][name], "instrument": model})

    def centre(f):
        x, y, w, h = f["rect"]
        return x + w / 2, y + h / 2

    def side(f):
        return S.MODELS[f["instrument"]].get("side", 1.0)

    for f in faces:
        RECTS[f["key"]] = tuple(f["rect"])
        if S.is_rect(f["instrument"]):
            continue
        room = min(f["rect"][2:])
        for g in faces:
            if g is f:
                continue
            (ax, ay), (bx, by) = centre(f), centre(g)
            other = min(g["rect"][2:]) * side(g)
            mine = room * side(f)
            # Apart along the axis they are furthest apart on: the cases' halves share it.
            sep = max(abs(ax - bx), abs(ay - by))
            if (mine + other) / 2 + CASE_GAP > sep:
                room = min(room, (sep - CASE_GAP) / side(f) * mine / (mine + other) * 2 / 1.0)
        LIMITS[f["key"]] = room / 1000
    return {f["key"]: f["instrument"] for f in faces}


def props(key, model):
    return {"instrument": model, "atlas_face": key}


def scale(model, diameter, key=None):
    """The empty's scale: the model's dial `diameter` (metres) across, or smaller where its
    neighbours leave less room (`key`: its face's)."""
    return min(diameter, LIMITS.get(key, diameter)) / S.MODELS[model]["d"]


def scale3(model, w, h, key=None):
    """The empty's scale for a face rectangle w x h (mm): a round model's dial its inscribed
    circle (`scale`), a rectangular one's case the largest that fits the rectangle."""
    spec = S.MODELS[model]
    if S.is_rect(model):
        k = min(w / 1000 / spec["w"], h / 1000 / spec["h"])
    else:
        k = scale(model, min(w, h) / 1000, key)
    return [k] * 3


def screen(face, name, r, *args, **kwargs):
    """Places the library instrument in the screen `name`'s place (the attitude indicator, the
    HSI) with the builder's `face(key, r, ...)`; False if it is a screen there."""
    if name not in SCREENS:
        return False
    face(SCREENS[name], r, *args, **kwargs)
    return True


def covers(instruments, faces, r):
    """A library instrument stands over the face rectangle r (its own knobs: no setting knob
    beside it)."""
    return any(faces.get(k) == r or RECTS.get(k) == tuple(r) for k in instruments)
