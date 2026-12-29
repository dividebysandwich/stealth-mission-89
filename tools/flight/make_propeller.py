#!/usr/bin/env python3
"""Writes the AC-130's propeller file: a Hamilton Standard 54H60 (four blades, 13.5 ft, 1020 rpm).

    python3 tools/flight/make_propeller.py

JSBSim's own table for it takes less than a tenth of the T56's power. The coefficients here come
from blade element and momentum theory with the propeller's size and activity factor (162).
Writes assets/fdm/HS-54H60.xml. Commit what it writes.
"""

import math
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "assets" / "fdm" / "HS-54H60.xml"
BLADES, DIAMETER, RPM, ACTIVITY = 4, 13.5, 1020, 162
CHORD = ACTIVITY / 6250 / 0.25  # of the diameter, the same all along
PITCHES = [10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 85]
ADVANCES = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.25, 2.5, 2.75, 3.0, 3.5, 4.0]


def section(alpha):
    """Lift and drag of a cambered blade section."""
    cl = 5.7 * (alpha + 0.05)
    past = max(abs(cl) - 1.5, 0.0)
    cl = math.copysign(min(abs(cl), 1.5), cl) * math.cos(min(abs(alpha), math.pi / 2)) ** 0.5
    return cl, 0.011 + 0.012 * (cl - 0.4) ** 2 + 0.07 * min(past, 4.0) ** 1.3


def coefficients(j, pitch):
    """Thrust and power coefficients (of n^2 D^4 and n^3 D^5) at an advance ratio."""
    ct = cp = 0.0
    n = 20
    for i in range(n):
        x = 0.2 + 0.8 * (i + 0.5) / n
        beta = math.atan(0.75 * math.tan(math.radians(pitch)) / x)
        solidity = BLADES * CHORD * 2 / (math.pi * x)
        turning, w = math.pi * x, 0.0
        for _ in range(200):
            axial = j + w
            phi = math.atan2(axial, turning)
            cl, cd = section(beta - phi)
            v2 = axial * axial + turning * turning
            thrust = solidity * v2 * (cl * math.cos(phi) - cd * math.sin(phi)) / 2
            # What the momentum of the air through this ring says it is.
            f = 2 / math.pi * math.acos(math.exp(-BLADES / 2 * (1 - x) / (x * max(math.sin(abs(phi)), 0.05))))
            through = j * j / 4 + thrust / (2 * f)
            w += 0.1 * ((math.sqrt(through) if through > 0 else j / 2) - j / 2 - w)
        ring = 0.8 / n
        blade = BLADES * CHORD * v2 / 4 * ring
        ct += blade * (cl * math.cos(phi) - cd * math.sin(phi))
        cp += blade * (cl * math.sin(phi) + cd * math.cos(phi)) * math.pi * x
    return ct, cp


def main():
    grid = [[coefficients(j, p) for p in PITCHES] for j in ADVANCES]

    def table(name, i):
        head = " " * 8 + "".join(f"{p:9d}" for p in PITCHES)
        rows = "\n".join(f"   {j:5.2f}" + "".join(f"{c[i]:9.4f}" for c in row)
                         for j, row in zip(ADVANCES, grid))
        return (f' <table name="{name}" type="internal">\n  <tableData>\n{head}\n{rows}\n'
                "  </tableData>\n </table>\n")

    OUT.write_text(f"""<?xml version="1.0"?>
<!-- Written by tools/flight/make_propeller.py: change it there. Hamilton Standard 54H60. -->
<propeller name="HS-54H60">
 <ixx unit="SLUG*FT2"> 150 </ixx>
 <diameter unit="FT"> {DIAMETER} </diameter>
 <numblades> {BLADES} </numblades>
 <minpitch> {PITCHES[0]} </minpitch>
 <maxpitch> {PITCHES[-1]} </maxpitch>
 <minrpm> {RPM} </minrpm>
 <maxrpm> {RPM} </maxrpm>
{table("C_THRUST", 0)}{table("C_POWER", 1)}</propeller>
""")
    power, rho, rps = 4591 * 550, 0.0023769, RPM / 60
    for knots in (0, 60, 120, 200, 300, 350):
        v = knots * 1.6878
        j = v / rps / DIAMETER
        lo, hi = 10.0, 60.0
        for _ in range(30):
            mid = (lo + hi) / 2
            if coefficients(j, mid)[1] * rho * rps**3 * DIAMETER**5 < power:
                lo = mid
            else:
                hi = mid
        t = coefficients(j, lo)[0] * rho * rps**2 * DIAMETER**4
        print(f"{knots} kt: {lo:.0f} degrees, {t:.0f} lbs, efficiency {t * v / power:.2f}")


main()
