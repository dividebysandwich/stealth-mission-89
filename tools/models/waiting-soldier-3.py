"""Standing, waving the right arm at someone far off, the left one at rest."""
import math
import sys
from pathlib import Path

from mathutils import Quaternion, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from waiting_soldier import (HIP, bent_leg, boot, build, curve, hail, pelvis, solve_arm,
                             solve_left_arm)

STANCE = Vector((0, 0, .91))


def legs():
    # Front foot carries the weight. The other boot braces behind, heel down.
    right = bent_leg(1, boot().rotated_z(-.38).scaled(1, (.233, -.216, 0)), [
        (.23, -.216, .19, -10), (.229, -.201, .23, -18), (.228, -.18, .27, -21),
        (.223, -.12, .366, -24), (.212, -.07, .438, -19), (.201, -.05, .494, -8),
        (.188, -.041, .561, -5), (.147, -.021, .672, -5),
        (.109, 0, .834, 0), (.098, 0, .892, 0)])
    left = bent_leg(-1, boot().rotated_z(.13).scaled(1, (-.196, .152, 0)), [
        (-.196, .152, .19, -9), (-.196, .163, .232, -11), (-.195, .17, .27, -13),
        (-.191, .201, .374, -10), (-.185, .223, .446, 1), (-.18, .216, .513, 15),
        (-.173, .176, .587, 29), (-.14, .121, .672, 31),
        (-.11, .025, .834, 25), (-.098, 0, .892, 23)])
    return right.add(left).add(pelvis().scaled(1, STANCE-HIP))


def pose(f):
    # He leans into the wave to be seen, and eases back while watching for an answer.
    lean = curve(f, [(0, 8), (52, 5), (100, 7), (130, 3), (170, 6), (192, 8)])
    sway = 2*math.sin(math.tau*f/192)
    look = curve(f, [(0, 3), (56, -4), (108, 2), (128, 15), (148, -9), (174, 3), (192, 3)])
    pitch = lean + curve(f, [(0, 4), (100, 4), (130, 1), (170, 4), (192, 4)])
    # The free arm hangs by the side, palm to the thigh.
    rest = Vector((.305, .04 + .008*math.sin(math.tau*f/96), .875))
    palm = Quaternion((0, 0, 1), math.pi) @ Quaternion((0, 1, 0), -math.pi/2)
    return (math.radians(-lean), math.radians(look), math.radians(pitch),
            *solve_arm(*hail(f), straighten=.6),
            math.radians(sway), *solve_left_arm(rest, Vector((.5, -1, 0)), palm, straighten=.6))


if __name__ == "__main__":
    build(3, pose, [(1, "Wave"), (101, "Watch for an answer"), (141, "Wave again")],
          legs=legs, hip=STANCE, lean=True)
