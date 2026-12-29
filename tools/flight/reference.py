"""Record short flights of the real JSBSim for crates/stealth-fdm's tests to compare with.

    python3 -m venv venv && venv/bin/pip install jsbsim==1.3.3
    venv/bin/python -I tools/flight/reference.py JSBSIM_CHECKOUT [aircraft...]

Reads the aircraft from a JSBSim checkout, takes their flight control systems out (the port
does not have them; the surfaces are set directly) and writes the stripped aircraft and
engines and one CSV per flight to crates/stealth-fdm/tests/data. The planet is a huge one that
does not turn, as near as JSBSim gets to the port's flat world.
"""

import csv
import math
import re
import sys
import tempfile
from pathlib import Path

import jsbsim

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "crates/stealth-fdm/tests/data"
DT = 1.0 / 120.0
G = 32.174049
RADIUS = 1.0e10
PLANET = f"""<?xml version="1.0"?>
<planet name="Flat">
 <semimajor_axis unit="FT">{RADIUS}</semimajor_axis>
 <semiminor_axis unit="FT">{RADIUS}</semiminor_axis>
 <rotation_rate unit="RAD/SEC">0.0</rotation_rate>
 <GM unit="FT3/SEC2">{G * RADIUS * RADIUS}</GM>
 <J2>0.0</J2>
</planet>
"""

# What a flight sets: column -> JSBSim property.
INPUTS = {
    "elevator": "fcs/elevator-pos-rad",
    "aileron": "fcs/aileron-pos-rad",
    "rudder": "fcs/rudder-pos-rad",
    "lef": "fcs/lef-pos-rad",
    "flaperon": "fcs/flaperon-mix-rad",
    "speedbrake": "fcs/speedbrake-pos-rad",
    "gear": "gear/gear-pos-norm",
    "throttle": "fcs/throttle-pos-norm",
    "brake_l": "fcs/left-brake-cmd-norm",
    "brake_r": "fcs/right-brake-cmd-norm",
    "steer": "fcs/steer-pos-deg",
}
# And one of a helicopter.
ROTOR_INPUTS = {
    "throttle": "fcs/throttle-pos-norm",
    "throttle1": "fcs/throttle-pos-norm[1]",
    "collective": "propulsion/engine/collective-ctrl-rad",
    "lateral": "propulsion/engine/lateral-ctrl-rad",
    "longitudinal": "propulsion/engine/longitudinal-ctrl-rad",
    "tail": "propulsion/engine[1]/antitorque-ctrl-rad",
}
ROTOR_OUTPUTS = {
    "rpm": "propulsion/engine/rotor-rpm",
    "torque": "propulsion/engine/torque-lbsft",
    "nu": "propulsion/engine/induced-inflow-ratio",
    "lambda": "propulsion/engine/inflow-ratio",
    "nu1": "propulsion/engine[1]/induced-inflow-ratio",
    "lambda1": "propulsion/engine[1]/inflow-ratio",
}
OUTPUTS = {
    "u": "velocities/u-fps",
    "v": "velocities/v-fps",
    "w": "velocities/w-fps",
    "p": "velocities/p-rad_sec",
    "q": "velocities/q-rad_sec",
    "r": "velocities/r-rad_sec",
    "phi": "attitude/phi-rad",
    "theta": "attitude/theta-rad",
    "psi": "attitude/psi-rad",
    "h": "position/h-sl-ft",
}


def strip(text):
    """The aircraft without what the port does not read."""
    text = text.replace("\r", "")
    for tag in ("flight_control", "autopilot", "system", "output", "external_reactions"):
        text = re.sub(rf"\n\s*<{tag}\b[^>]*/>", "", text)
        text = re.sub(rf"\n\s*<{tag}\b[^>]*>.*?\n\s*</{tag}>", "", text, flags=re.S)
    # Drop tanks that are empty.
    return re.sub(
        r"\n\s*<tank\b(?:(?!</tank>).)*?<contents[^>]*>\s*0(?:\.0*)?\s*</contents>.*?</tank>",
        "", text, flags=re.S)


def helicopter(text):
    """The AH-1S without what its flight control system works out for its aerodynamics."""
    text = re.sub(r"\s*<feed>\d</feed>", "", text)
    text = re.sub(r"aero/(theta|phi)-downwash-delayed-rad", r"propulsion/engine/\1-downwash-rad", text)
    return text.replace("<property> fcs/var-incidence-ht-rad </property>", "<value> 0 </value>")


def declare(text):
    """The surfaces' properties, for JSBSim to find while it reads the aerodynamics."""
    names = "".join(f"<property>{p}</property>" for p in INPUTS.values())
    return text.replace("<aerodynamics>", f'<flight_control name="none">{names}</flight_control><aerodynamics>', 1)


def with_propeller(text):
    """The F-16 with the AC-130's engine and propeller, askew, in the place of its own."""
    text = re.sub(r'<engine file="[^"]+"', '<engine file="T56-A-15"', text)
    text = text.replace('<thruster file="direct">',
                        '<thruster file="HS-54H60"> <sense> -1 </sense> <p_factor> 8 </p_factor>')
    return re.sub(r'(<orient unit="DEG">.*?<pitch>)[^<]*(</pitch>.*?<yaw>)[^<]*(</yaw>)',
                  r"\1 4 \2 3 \3", text, count=1, flags=re.S)


# name: aircraft, seconds, start, inputs as {second: {column: value}}, lbs in each tank
AIR = {"ic/vt-fps": 700.0, "ic/h-sl-ft": 15000.0, "ic/alpha-deg": 3.0, "ic/theta-deg": 3.0}
FLIGHTS = {
    "f16_fall": ("f16", 5, {"ic/h-sl-ft": 30000.0}, {0: {}}, 0.0),
    "f16_level": ("f16", 5, AIR, {0: {"throttle": 0.6, "elevator": -0.03}}, 1500.0),
    "f16_surfaces": (
        "f16",
        5,
        AIR,
        {
            0: {"throttle": 1.0, "elevator": -0.03, "lef": 0.05},
            0.5: {"elevator": -0.1},
            1.0: {"elevator": -0.02, "aileron": 0.1},
            1.5: {"aileron": -0.1, "flaperon": 0.1},
            2.0: {"aileron": 0.0, "rudder": 0.1},
            2.5: {"rudder": 0.0, "speedbrake": 0.6, "gear": 1.0},
        },
        1500.0,
    ),
    "f16_reheat": (
        "f16",
        5,
        {"ic/vt-fps": 1200.0, "ic/h-sl-ft": 38000.0, "ic/alpha-deg": 2.0, "ic/theta-deg": 10.0, "ic/beta-deg": 2.0},
        {0: {"throttle": 1.7, "elevator": -0.02}},
        1500.0,
    ),
    "f16_drop": (
        "f16", 6, {"ic/h-sl-ft": 9.0, "ic/phi-deg": 3.0}, {0: {"gear": 1.0}}, 1500.0),
    "f16_roll": (
        "f16",
        8,
        {"ic/h-sl-ft": 6.0, "ic/u-fps": 120.0},
        {0: {"gear": 1.0}, 2.0: {"steer": 3.0}, 4.0: {"steer": 0.0, "brake_l": 0.6, "brake_r": 0.6}},
        1500.0,
    ),
    "propeller": (
        "f16prop",
        5,
        {"ic/vt-fps": 420.0, "ic/h-sl-ft": 10000.0, "ic/alpha-deg": 5.0, "ic/theta-deg": 5.0},
        # (It starts from a standstill, where power is a torque without end: gently.)
        {
            0: {"elevator": -0.05, "throttle": 0.02},
            0.3: {"throttle": 0.1},
            0.6: {"throttle": 0.4},
            2.0: {"throttle": 1.0},
            3.5: {"throttle": 0.3, "rudder": 0.05},
        },
        1500.0,
    ),
    # (JSBSim has the rotors turning steadily by the start.)
    "rotor_hover": (
        "ah1s",
        6,
        {"ic/h-sl-ft": 60.0},
        {
            0: {"throttle": 0.8, "collective": 0.25, "tail": 0.12},
            1.5: {"lateral": -0.02, "longitudinal": 0.01},
            2.5: {"tail": 0.16},
            3.5: {"collective": 0.24, "lateral": 0.01},
            5.0: {"throttle": 0.0},
        },
        0.0,
    ),
    "rotor_cruise": (
        "ah1s",
        6,
        {"ic/h-sl-ft": 4000.0, "ic/u-fps": 200.0, "ic/v-fps": 12.0},
        {
            0: {"throttle": 0.7, "collective": 0.25, "tail": 0.03},
            1.0: {"longitudinal": 0.05},
            2.0: {"longitudinal": 0.08, "lateral": -0.02},
            3.0: {"longitudinal": 0.05, "tail": 0.06},
            4.0: {"throttle": 0.2},
        },
        0.0,
    ),
    "f16_belly": (
        "f16", 5, {"ic/h-sl-ft": 5.0, "ic/u-fps": 150.0}, {0: {"gear": 0.0}}, 1500.0),
}


def fly(root, planet, name):
    aircraft, seconds, start, inputs, fuel = FLIGHTS[name]
    fdm = jsbsim.FGFDMExec(str(root))
    fdm.set_debug_level(0)
    fdm.set_dt(DT)
    if not fdm.load_planet(str(planet), False) or not fdm.load_model(aircraft):
        raise SystemExit(f"cannot load {aircraft}")
    for i in range((root / "aircraft" / aircraft / f"{aircraft}.xml").read_text().count("<tank ")):
        fdm[f"propulsion/tank[{i}]/contents-lbs"] = fuel
    fdm["propulsion/fuel_freeze"] = 1
    rotor = aircraft == "ah1s"
    columns = ROTOR_INPUTS if rotor else INPUTS
    outputs = {**OUTPUTS, **ROTOR_OUTPUTS} if rotor else OUTPUTS
    now = dict.fromkeys(columns, 0.0)
    now.update(inputs[0])

    def set_inputs():
        for column, prop in columns.items():
            fdm[prop] = now[column]
        fdm["fcs/throttle-cmd-norm"] = now["throttle"]
        if aircraft == "f16prop":
            # The core follows at once, as the port is told.
            fdm["propulsion/engine/n2"] = 60.0 + 40.0 * now["throttle"]

    for prop, value in {"ic/lat-geod-deg": 0.0, "ic/long-gc-deg": 0.0, "ic/terrain-elevation-ft": 0.0, **start}.items():
        fdm[prop] = value
    set_inputs()
    if now["throttle"] > 0.0 or aircraft == "f16prop":
        fdm["propulsion/set-running"] = -1
    fdm.run_ic()
    path = DATA / f"{name}.csv"
    with path.open("w", newline="") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(["t", "north", "east", *outputs, "weight", *columns])
        steps = round(seconds / DT)
        for i in range(steps + 1):
            if i % 12 == 0:
                now.update(inputs.get(round(i * DT, 3), {}))
                place = [math.radians(fdm[p]) * RADIUS for p in ("position/lat-gc-deg", "position/long-gc-deg")]
                row = [i * DT, *place, *(fdm[p] for p in outputs.values()), fdm["inertia/weight-lbs"]]
                out.writerow([f"{x:.9g}" for x in [*row, *now.values()]])
            set_inputs()
            fdm.run()
    print(name, "steps", steps, "end h", fdm["position/h-sl-ft"], "u", fdm["velocities/u-fps"])


def main():
    checkout = Path(sys.argv[1])
    wanted = sys.argv[2:]
    DATA.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        planet = root / "flat.xml"
        planet.write_text(PLANET)
        (root / "engine").mkdir()
        for name in {f[0] for f in FLIGHTS.values()}:
            source = name.removesuffix("prop")
            text = strip((checkout / f"aircraft/{source}/{source}.xml").read_text(errors="replace"))
            if source != name:
                text = with_propeller(text)
            if name == "ah1s":
                text = helicopter(text)
            (DATA / f"{name}.xml").write_text(text)
            (root / "aircraft" / name).mkdir(parents=True)
            (root / "aircraft" / name / f"{name}.xml").write_text(declare(text))
            for engine in set(re.findall(r'<(?:engine|thruster) file="([^"]+)"', text)):
                own = ROOT / f"assets/fdm/{engine}.xml"
                places = [checkout / "engine", checkout / f"aircraft/{name}/Engines"]
                found = [p for p in (d / f"{engine}.xml" for d in places) if p.exists()]
                source = (found[0] if found else own).read_text(errors="replace")
                if name == "f16prop":
                    source = source.replace("<value> 0.06 </value>", "<value> 0 </value>")
                (root / "engine" / f"{engine}.xml").write_text(source)
                if engine != "direct":
                    (DATA / f"{engine}.xml").write_text(source)
        for name, flight in FLIGHTS.items():
            if not wanted or flight[0] in wanted:
                fly(root, planet, name)


main()
