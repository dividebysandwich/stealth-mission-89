"""On the left knee, the right hand on the other one, waving the left arm at someone far off."""
import math
import sys
from pathlib import Path

from mathutils import Quaternion, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from waiting_soldier import (HIP, bent_leg, boot, build, curve, hail, pelvis, solve_arm,
                             solve_left_arm)

SEAT = Vector((0, 0, .557))


def legs():
    # The right sole is flat. Roll the left boot onto its toe behind the planted knee.
    planted = boot().rotated_z(-.2).scaled(1, (.224, .441, 0))
    right = bent_leg(1, planted, [
        (.224, .441, .19, 0), (.224, .439, .232, 1), (.224, .438, .27, 2),
        (.22, .43, .37, 6), (.21, .416, .446, 19), (.20, .378, .493, 49),
        (.18, .318, .515, 76), (.147, .211, .525, 87),
        (.108, .058, .52, 94), (.097, .0, .515, 94)])
    shoe = boot().rotated_x(-1.35)
    shoe = shoe.scaled(1, (-.163, -.515, -shoe.bounds()[0].z))
    left = bent_leg(-1, shoe, [
        (-.163, -.327, .242, -83), (-.163, -.278, .237, -96),
        (-.163, -.24, .216, -110), (-.16, -.133, .151, -113),
        (-.16, -.043, .108, -96), (-.16, .038, .085, -60),
        (-.153, .084, .169, -17), (-.14, .067, .28, 8),
        (-.115, .022, .455, 12), (-.1, .0, .526, 12)])
    return right.add(left).add(pelvis().scaled(1, SEAT-HIP))


def pose(f):
    # He straightens up to be seen while waving, and settles during the pause.
    lean = curve(f, [(0, 7), (60, 5), (100, 6), (130, 11), (170, 6), (192, 7)])
    sway = 2*math.sin(math.tau*f/192)
    look = curve(f, [(0, -3), (52, 4), (108, -2), (128, -14), (146, 9), (174, -3), (192, -3)])
    pitch = lean + curve(f, [(0, 4), (100, 4), (130, 1), (170, 4), (192, 4)])
    # The right hand stays on the knee: undo the torso's motion around the hips.
    torso = (Quaternion((1, 0, 0), math.radians(-lean))
             @ Quaternion((0, 1, 0), math.radians(sway))).inverted()
    wrist = HIP + torso @ (Vector((.232, .340, .636)) - SEAT)
    # Fingers angled in across the kneecap, as a hand falls at rest.
    palm = (torso @ Quaternion((1, 0, 0), -.45)
            @ Quaternion((0, 0, 1), math.radians(40-90)))
    return (math.radians(-lean), math.radians(look), math.radians(pitch),
            *solve_arm(wrist, Vector((1, -.5, 0)), palm),
            math.radians(sway), *solve_left_arm(*hail(f), straighten=.6))


if __name__ == "__main__":
    build(2, pose, [(1, "Wave"), (101, "Watch for an answer"), (141, "Wave again")],
          legs=legs, hip=SEAT, lean=True)
