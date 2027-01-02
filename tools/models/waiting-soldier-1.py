"""Standing lookout. Run Blender from the repository root with -b -P tools/models/waiting-soldier-1.py."""
import math
import sys
from pathlib import Path

from mathutils import Euler, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from waiting_soldier import DOWN, build, curve, solve_arm


def reach(lift):
    """Two rigid links. The elbow rides outwards as the wrist approaches the brow."""
    start = Vector((.281, .046, .832))
    end = Vector((.143, .228, 1.713))
    wrist = start.lerp(end, lift) + Vector((.113, .263, 0)) * (4*lift*(1-lift))
    pole = Vector((.45 + .6*lift, -.55 + 1.27*lift, -.8))
    relaxed = Euler((math.pi, -1.47, -.16)).to_quaternion()
    shade = Euler((.11, .047, -.132)).to_quaternion()
    reach_out = Euler((-math.pi/2, 0, -math.pi/2)).to_quaternion()
    # Roll from palm-in through a thumb-up reach to palm-down above the brow.
    palm = relaxed.slerp(reach_out, lift).slerp(reach_out.slerp(shade, lift), lift)
    if lift == 0:
        assert (palm @ DOWN).x < -.97
        assert (palm @ Vector((0, -1, 0))).y > .95
    return solve_arm(wrist, pole, palm)


def pose(f):
    # The eyes lead the sweep. The hand stays at the visor through both pauses.
    yaw = curve(f, [(0, 0), (26, -6), (57, -31), (74, -29), (117, 32),
                    (133, 31), (168, 4), (192, 0)])
    look = curve(f, [(0, -6), (14, -21), (39, -2), (70, -2), (85, 4),
                     (120, 1), (139, -2), (163, -19), (192, -6)])
    pitch = curve(f, [(0, -6), (23, 5), (45, 3), (68, 7), (93, 2),
                      (126, 6), (146, 3), (170, -9), (192, -6)])
    lift = curve(f, [(0, 0), (21, 0), (43, 1), (141, 1), (165, 0), (192, 0)])
    return math.radians(yaw), math.radians(look), math.radians(pitch), *reach(lift)


if __name__ == "__main__":
    build(1, pose, [(1, "Wait"), (22, "Raise hand"), (58, "Look right"),
                    (118, "Look left"), (142, "Lower hand")])
