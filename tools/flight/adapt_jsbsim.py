#!/usr/bin/env python3
"""Makes the game's F-15E, F-4E and AC-130 flight model files of JSBSim's F-15, F-4N and C-130.

    python3 -I tools/flight/adapt_jsbsim.py JSBSIM_CHECKOUT

JSBSim calls these three rough (beta, alpha, beta). What is changed is all here, and said in each
file's header. They are not to be sold, so they are kept apart from the game's other flight model
files, in assets/fdm-nc, and never compiled into the program. Commit what it writes.
"""

import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UPSTREAM = Path(sys.argv[1])


def element(xml):
    return ET.fromstring(xml)


class Aircraft:
    def __init__(self, path, title):
        self.root = ET.fromstring((UPSTREAM / "aircraft" / path).read_bytes().replace(b"\r", b""))
        self.root.set("name", title)
        for tag in ("flight_control", "system", "external_reactions", "output"):
            for e in self.root.findall(tag):
                self.root.remove(e)
        self.aero = self.root.find("aerodynamics")

    def note(self, text):
        n = ET.SubElement(self.root.find("fileheader"), "note")
        n.text = "Changed for Stealth Mission 89 (2026-12): " + " ".join(text.split())

    def set(self, path, value):
        e = self.root.find(path)
        assert e is not None, path
        e.text = f" {value} "

    def function(self, name):
        f = self.aero.find(f".//function[@name='aero/coefficient/{name}']")
        assert f is not None, name
        return f

    def value(self, name, v):
        """The one number of a coefficient."""
        e, = self.function(name).iter("value")
        e.text = f" {v} "

    def drop(self, *names):
        for name in names:
            f = self.function(name)
            for axis in self.aero.findall("axis"):
                if f in list(axis):
                    axis.remove(f)

    def table(self, name, rows):
        """New rows for a coefficient's table: numbers, a list of them, or a function of the old."""
        d, = self.function(name).iter("tableData")
        if callable(rows):
            rows = [rows([float(v) for v in line.split()])
                    for line in d.text.strip().splitlines()]
        d.text = "\n" + "\n".join("     " + " ".join(f"{v:9.4f}" for v in r) for r in rows) + "\n    "

    def rename(self, name, old, new):
        for p in self.function(name).iter("property"):
            if p.text.strip() == old:
                p.text = new

    def add(self, axis, name, about, prop, v):
        """A force coefficient of one property."""
        self.aero.find(f"axis[@name='{axis}']").append(element(
            f'<function name="aero/coefficient/{name}"><description>{about}</description><product>'
            "<property>aero/qbar-psf</property><property>metrics/Sw-sqft</property>"
            f"<property>{prop}</property><value> {v} </value></product></function>"))

    def add_table(self, axis, name, about, prop, rows):
        data = "\n".join(f"     {x} {v}" for x, v in rows)
        self.aero.find(f"axis[@name='{axis}']").append(element(
            f'<function name="aero/coefficient/{name}"><description>{about}</description><product>'
            "<property>aero/qbar-psf</property><property>metrics/Sw-sqft</property>"
            f"<table><independentVar>{prop}</independentVar><tableData>\n{data}\n</tableData></table>"
            "</product></function>"))

    def contact(self, name, x, y, z, spring):
        """A point of the airframe that touches the ground without the wheels (inches)."""
        self.root.find("ground_reactions").append(element(
            f'<contact type="STRUCTURE" name="{name}"><location unit="IN"><x> {x} </x><y> {y} </y>'
            f"<z> {z} </z></location><static_friction> 0.2 </static_friction>"
            "<dynamic_friction> 0.2 </dynamic_friction><rolling_friction> 0.2 </rolling_friction>"
            f'<spring_coeff unit="LBS/FT"> {spring} </spring_coeff>'
            f'<damping_coeff unit="LBS/FT/SEC"> {spring / 5:.0f} </damping_coeff></contact>'))

    def drop_contacts(self, *names):
        g = self.root.find("ground_reactions")
        for c in g.findall("contact"):
            if c.get("name") in names:
                g.remove(c)

    def write(self, name):
        ET.indent(self.root, " ")
        text = ET.tostring(self.root, encoding="unicode")
        out = ROOT / "assets/fdm-nc" / f"{name}.xml"
        out.parent.mkdir(exist_ok=True)
        out.write_text('<?xml version="1.0"?>\n<!-- Written by tools/flight/adapt_jsbsim.py: '
                       f"change it there. -->\n{text}\n")
        print(out.relative_to(ROOT))


def scale(by):
    return lambda row: [row[0], *(v * by for v in row[1:])]


def f15e():
    a = Aircraft("f15/f15.xml", "F-15E")
    # (With its pilot, a point mass of 230 lbs.)
    a.set("mass_balance/emptywt", 31470)
    for t in a.root.findall("propulsion/tank"):
        t.find("capacity").text = " 11450 "
    # The wing and tail tips and the belly are not wheels; the gear is the heavier aircraft's.
    a.drop_contacts("WT_LEFT", "WT_RIGHT", "VT_LEFT", "VT_RIGHT", "RADOME", "BELLY")
    for c in a.root.findall("ground_reactions/contact"):
        for tag, by in (("spring_coeff", 2.4), ("damping_coeff", 1.6)):
            c.find(tag).text = f" {float(c.find(tag).text) * by:.0f} "
    for name, x, y, z in [("RADOME", -648, 0, -17), ("BELLY_FRONT", -450, 0, -37),
                          ("BELLY_LEFT", -187, -45, -37), ("BELLY_RIGHT", -187, 45, -37),
                          ("TAIL", 47, 0, -5), ("WT_LEFT", -92, -257, 10), ("WT_RIGHT", -92, 257, 10),
                          ("VT_LEFT", 47, -70, 134), ("VT_RIGHT", 47, 70, 134)]:
        a.contact(name, x, y, z, 25000)
    a.drop("CLadot", "CLq", "CDi", "CYda")
    lift = [(-0.349, -1.0), (-0.262, -0.86), (-0.175, -0.58), (-0.087, -0.26), (0.0, 0.06),
            (0.07, 0.32), (0.14, 0.58), (0.209, 0.83), (0.279, 1.06), (0.349, 1.26), (0.419, 1.38),
            (0.489, 1.4), (0.559, 1.35), (0.698, 1.22), (0.785, 1.09), (0.873, 1.05)]
    a.table("CLalpha", [(0.5, 1.4)] + [(x, v, v * 0.6) for x, v in lift])
    a.value("CLDe", 0.4)
    a.table("CDalpha", lambda r: r if len(r) == 2 else
            [r[0], 0.021 + max(r[1] - 0.0147, 0) * 0.62, 0.021 + max(r[1] - 0.0147, 0) * 0.62])
    a.add_table("DRAG", "CDmach", "Wave drag", "velocities/mach",
                [(0, 0), (0.82, 0), (0.95, 0.018), (1.08, 0.034), (1.3, 0.030), (1.6, 0.024),
                 (2.5, 0.028)])
    a.table("CDbeta", scale(0.1))
    a.add("DRAG", "CDgear", "Drag of the gear", "gear/gear-pos-norm", 0.022)
    a.add("DRAG", "CDflap", "Drag of the flaps", "fcs/flap-pos-norm", 0.05)
    a.add("DRAG", "CDsb", "Drag of the speed brake", "fcs/speedbrake-pos-norm", 0.14)
    a.add("DRAG", "CDidle", "Spillage drag of the engines throttled back", "fcs/idle-drag-norm",
          0.024)
    a.add("LIFT", "CLflap", "Lift of the flaps", "fcs/flap-pos-norm", 0.15)
    a.value("Clr", 0.1)
    a.table("ClDa", scale(5.0))
    a.table("Cmalpha", [(-0.349, -0.4), (-0.131, -0.1), (0.0, -0.14), (0.279, -0.3),
                        (0.419, -0.36), (0.873, -0.36)])
    a.value("Cmde", -0.9)
    a.note("""the flight control system is taken out (the game's own flies it). The weights and the
        gear's stiffness are the F-15E's with its conformal tanks. The wing keeps more of its lift
        past the speed of sound (JSBSim's loses three quarters of it at Mach 1.4) and close to the
        stall, without the kinks. Drag: one induced
        drag, not two on top of each other, and less of it; the wave drag, gear, flaps, speed brake
        and conformal tanks added; a tenth of the drag of slipping. The flaps lift. The tail turns
        the aircraft twice as hard and the wing holds it less stiffly, so that the stall is within
        reach; the roll control includes the tail's halves working against each other. Parts of the
        airframe that touch the ground are no longer wheels.""")
    a.write("f15e")


def f4e():
    a = Aircraft("F4N/F4N.xml", "F-4E")
    a.set("mass_balance/emptywt", 30300)
    a.drop_contacts("LEFT_WING", "RIGHT_WING")
    for name, x, y, z in [("RADOME", -400, 0, -10), ("BELLY_FRONT", -150, 0, -32),
                          ("BELLY_LEFT", 60, -40, -34), ("BELLY_RIGHT", 60, 40, -34),
                          ("TAIL", 330, 0, 5), ("LEFT_WING", 118, -230, -5),
                          ("RIGHT_WING", 118, 230, -5), ("FIN", 330, 0, 110)]:
        a.contact(name, x, y, z, 30000)
    for e in a.root.findall("propulsion/engine"):
        e.set("file", "J79-GE-17A")
    a.table("CLalpha", [(-1.3, -0.05), (-0.45, -0.6), (-0.26, -0.92), (0.0, 0.08), (0.24, 1.04),
                        (0.37, 1.48), (0.45, 1.33), (0.6, 0.9), (1.3, 0.05)])
    a.drop("dCLBLC", "dCLsb")
    a.value("dCLflap", 0.3)
    a.value("CDflap", 0.06)
    a.value("CDsb", 0.10)
    a.value("CDi", 0.12)
    a.table("CDmach", [(0, 0), (0.8, 0), (0.92, 0.014), (1.1, 0.031), (1.4, 0.026), (2.0, 0.027),
                       (2.5, 0.027)])
    a.table("Clda", [(0.0, 0.18), (0.8, 0.13), (2.0, 0.06)])
    a.add("DRAG", "CDidle", "Spillage drag of the engines throttled back", "fcs/idle-drag-norm",
          0.024)
    a.note("""the flight control and other systems are taken out (the game's own do their work). The
        empty weight is the F-4E's, and so are its J79-GE-17 engines. Its slatted wing stalls later
        and lifts more (JSBSim's F-4N has none); the lift of the flaps includes the blowing. The ailerons
        with their spoilers turn it faster slow; the wave drag and the drag of flaps and speed
        brakes give the game's speeds. The wing tips are where
        they belong (JSBSim's are 19 inches out, not feet), and more of the airframe can touch the
        ground.""")
    a.write("f4e")


def c130():
    a = Aircraft("C130/C130.xml", "AC-130H")
    a.set("metrics/wingarea", 1745)
    a.set("metrics/chord", 13.7)
    a.set("metrics/htailarea", 545)
    a.set("metrics/vtailarea", 300)
    a.set("mass_balance/emptywt", 100000)
    for tag, v in [("ixx", 1.3e6), ("iyy", 1.0e6), ("izz", 2.1e6)]:
        a.set(f"mass_balance/{tag}", f"{v:.0f}")
    for t in a.root.findall("propulsion/tank"):
        t.find("capacity").text = " 11000 "
    for e, y in zip(a.root.findall("propulsion/engine"), (-396, -198, 198, 396)):
        e.set("file", "T56-A-15")
        t = e.find("thruster")
        t.set("file", "HS-54H60")
        at = (t if t.find("location") is not None else e).find("location")
        at.find("x").text, at.find("y").text = " 480 ", f" {y} "
        at.find("z").text = " -20 "
    for c in a.root.findall("ground_reactions/contact"):
        if "MLG" in c.get("name"):
            c.find("location/x").text = " 628 "
            c.find("location/y").text = " -86 " if "LEFT" in c.get("name") else " 86 "
    for name, x, y, z in [("RADOME", 0, 0, -60), ("BELLY_FRONT", 200, 0, -110),
                          ("BELLY_LEFT", 640, -60, -110), ("BELLY_RIGHT", 640, 60, -110),
                          ("TAIL", 1150, 0, 0), ("LEFT_WING", 590, -795, 40),
                          ("RIGHT_WING", 590, 795, 40), ("FIN", 1100, 0, 320)]:
        a.contact(name, x, y, z, 60000)
    a.value("CDi", 0.045)
    a.table("CD0", lambda r: [r[0], r[1] + 0.006])
    for name, v in [("dCLflap", 0.8), ("CDflap", 0.05)]:
        a.rename(name, "fcs/flap-pos-deg", "fcs/flap-pos-norm")
        a.value(name, v)
    a.value("CDsb", 0)
    a.note("""the flight control system is taken out (the game's own flies it). The wing, tail and fin
        have the C-130's real areas (JSBSim's wing has 3070 square feet), the weights are the
        AC-130H's, the inertias in keeping. JSBSim's engine gives its propeller 18 horsepower: here
        it has the T56-A-15 and the Hamilton Standard 54H60, each where it belongs along the wing.
        The main wheels are under the fuselage, a little further back; more of the airframe can touch
        the ground. The guns and their fairings add drag. The lift and drag of the flaps go with how far out they are.""")
    a.write("c130")


def j79():
    """The F-4E's J79-GE-17A: the GE-11A of JSBSim's F-4N, stronger."""
    text = (UPSTREAM / "engine/J79-GE-11A.xml").read_bytes().replace(b"\r", b"").decode()
    text = re.sub(r"<milthrust>[^<]*", "<milthrust> 11870.0 ", text)
    text = re.sub(r"<maxthrust>[^<]*", "<maxthrust> 17900.0 ", text)
    # The afterburner gains more with speed.
    head, reheat = text.split('<function name="AugThrust">')

    def row(m):
        v = [float(x) for x in m.group(0).split()]
        return "     " + f"{v[0]:.1f}  " + "  ".join(f"{x * (1 + 0.25 * v[0]):.4f}" for x in v[1:])

    reheat = re.sub(r"^ +\d\.\d( +[\d.]+){8}$", row, reheat, flags=re.M)
    text = head + '<function name="AugThrust">' + reheat
    text = text.replace(" File:     J79-GE-11A.xml", " File:     J79-GE-17A.xml")
    text = text.replace("-->", "\n  Changed for Stealth Mission 89 (2026-12) from JSBSim's J79-GE-11A: "
                        "the thrust, and\n  how the afterburner's grows with speed.\n-->", 1)
    (ROOT / "assets/fdm/J79-GE-17A.xml").write_text(text)


f15e()
f4e()
c130()
j79()
