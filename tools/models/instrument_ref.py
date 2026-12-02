# The cockpit builders' side of the analog instruments placed by reference: the layout JSON
# names the library model in a dial's place (`instrument`, src/cockpit3d/instruments.rs
# `model_for`); the builder puts an empty there instead of a bezel and an atlas disc, with the
# `instrument` and `atlas_face` extras, scaled so the model's dial is the face's size. The game
# spawns the library model's parts (assets/models/instruments.glb) under it.
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import instrument_spec as S  # noqa: E402


# Each instrument's largest dial (metres) its neighbours leave room for (`of_layout`).
LIMITS = {}
# Room left between two instruments' cases (mm).
CASE_GAP = 1.0


def of_layout(layout):
    """The faces' library models by face key. Notes how large each one's dial may be: its case
    clear of its neighbours' (the layouts were spaced for thin bezels)."""
    faces = [f for f in layout["faces"] if f.get("instrument")]

    def centre(f):
        x, y, w, h = f["rect"]
        return x + w / 2, y + h / 2

    for f in faces:
        side = S.MODELS[f["instrument"]]["side"]
        room = min(f["rect"][2:])
        for g in faces:
            if g is f:
                continue
            (ax, ay), (bx, by) = centre(f), centre(g)
            other = min(g["rect"][2:]) * S.MODELS[g["instrument"]]["side"]
            mine = room * side
            # Apart along the axis they are furthest apart on: the cases' halves share it.
            sep = max(abs(ax - bx), abs(ay - by))
            if (mine + other) / 2 + CASE_GAP > sep:
                room = min(room, (sep - CASE_GAP) / side * mine / (mine + other) * 2 / 1.0)
        LIMITS[f["key"]] = room / 1000
    return {f["key"]: f["instrument"] for f in faces}


def props(key, model):
    return {"instrument": model, "atlas_face": key}


def scale(model, diameter, key=None):
    """The empty's scale: the model's dial `diameter` (metres) across, or smaller where its
    neighbours leave less room (`key`: its face's)."""
    return min(diameter, LIMITS.get(key, diameter)) / S.MODELS[model]["d"]


def covers(instruments, faces, r):
    """A library instrument stands over the face rectangle r (its own knobs: no setting knob
    beside it)."""
    return any(faces.get(k) == r for k in instruments)
