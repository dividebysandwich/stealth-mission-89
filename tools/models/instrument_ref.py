# The cockpit builders' side of the analog instruments placed by reference: the layout JSON
# names the library model in a dial's place (`instrument`, src/cockpit3d/instruments.rs
# `model_for`); the builder puts an empty there instead of a bezel and an atlas disc, with the
# `instrument` and `atlas_face` extras, scaled so the model's dial is the face's size. The game
# spawns the library model's parts (assets/models/instruments.glb) under it.
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import instrument_spec as S  # noqa: E402


def of_layout(layout):
    """The faces' library models by face key."""
    return {f["key"]: f["instrument"] for f in layout["faces"] if f.get("instrument")}


def props(key, model):
    return {"instrument": model, "atlas_face": key}


def scale(model, diameter):
    """The empty's scale: the model's dial `diameter` (metres) across."""
    return diameter / S.MODELS[model]["d"]


def covers(instruments, faces, r):
    """A library instrument stands over the face rectangle r (its own knobs: no setting knob
    beside it)."""
    return any(faces.get(k) == r for k in instruments)
