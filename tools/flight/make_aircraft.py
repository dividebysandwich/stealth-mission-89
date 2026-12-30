#!/usr/bin/env python3
"""Writes the flight model files (JSBSim's XML) of the aircraft JSBSim has no data for.

    python3 tools/flight/make_aircraft.py [name ...]

The lift, drag, thrust and weights are the game's own (the `Aero` constants in
src/flight/modern.rs, read from there), so the speeds, climbs and stalls are those the game has
always had. What a point-mass model doesn't need is added here: the size of the aircraft, its
inertias from typical radii of gyration, stability, damping and control derivatives from the usual
textbook estimates (Roskam, Stevens and Lewis), and a landing gear on which it stands level. They
make a plausible aircraft of the type, not a measured one.

Writes assets/fdm/<name>.xml and <name>_engine.xml. Commit what it writes.
"""

import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets" / "fdm"
G = 32.174
# The thrust falls with the air's density to this power (about a third of it left at 36,000 ft).
THRUST_LAPSE = 0.8

# Name: the `Aero` constant, a title, span and length (ft), mean chord (ft), engines and how far
# from the middle they sit (ft), the wheelbase and track (ft), how high the centre of gravity is
# (ft), what the pitch control is ("tail", "canard" or "elevon"), and a tail's volume (its area
# times its arm, over the wing's area times the chord; 0.32 if not given). "stiff" is how the
# aircraft turns back to its angle of attack (Cm per radian; about neutral if not given: a
# fly-by-wire aircraft), "gyration" the radii of gyration as shares of the half span, half length
# and their mean.
AIRCRAFT = {
    "f117": dict(aero="F117", title="Lockheed F-117A", span=43.3, length=65.9, chord=22.0,
                 engines=2, engine_y=4.5, base=20.0, track=14.0, height=6.5, pitch="elevon"),
    "f35c": dict(aero="F35C", title="Lockheed Martin F-35C", span=43.0, length=51.5, chord=17.5,
                 engines=1, engine_y=0.0, base=18.5, track=14.0, height=7.0, pitch="tail"),
    "fa18e": dict(aero="FA18E", title="Boeing F/A-18E", span=44.7, length=60.2, chord=12.5,
                  engines=2, engine_y=1.8, base=17.8, track=10.5, height=6.5, pitch="tail"),
    "rafale": dict(aero="RAFALE", title="Dassault Rafale C", span=35.8, length=50.2, chord=16.5,
                   engines=2, engine_y=1.6, base=17.4, track=9.3, height=6.5, pitch="canard"),
    "typhoon": dict(aero="TYPHOON", title="Eurofighter Typhoon", span=35.9, length=52.3,
                    chord=17.0, engines=2, engine_y=1.7, base=15.5, track=11.5, height=6.5,
                    pitch="canard"),
    "tornado": dict(aero="TORNADO", title="Panavia Tornado GR4", span=45.6, length=54.9, chord=8.5,
                    engines=2, engine_y=1.8, base=20.3, track=10.2, height=6.5, pitch="tail",
                    # (Big tailerons far behind a small wing.)
                    tail=0.95),
    "f14b": dict(aero="F14B", title="Grumman F-14B", span=64.1, length=62.7, chord=9.8,
                 engines=2, engine_y=4.5, base=23.0, track=16.4, height=7.0, pitch="tail",
                 tail=0.6, stiff=-0.45),
    "f111": dict(aero="F111", title="General Dynamics F-111F", span=63.0, length=75.5, chord=9.0,
                 engines=2, engine_y=2.2, base=24.4, track=10.0, height=7.0, pitch="tail",
                 tail=0.8, stiff=-0.6),
    "a6": dict(aero="A6", title="Grumman A-6C", span=53.0, length=54.8, chord=10.9,
               engines=2, engine_y=2.5, base=17.2, track=10.9, height=6.5, pitch="tail",
               tail=0.5, stiff=-0.4),
    "a10": dict(aero="A10", title="Fairchild Republic A-10C", span=57.5, length=53.3, chord=8.8,
                engines=2, engine_y=4.3, base=17.7, track=17.2, height=6.5, pitch="tail",
                tail=0.6, stiff=-0.5),
    "av8b": dict(aero="AV8B", title="McDonnell Douglas AV-8B", span=30.3, length=46.3, chord=8.3,
                 engines=1, engine_y=0.0, base=11.4, track=12.0, height=5.5, pitch="tail",
                 stiff=-0.25,
                 # (Its thrust through the nozzles about the centre of gravity; nose up on the
                 # ground as `Vtol::ground_pitch` has it.)
                 nozzles=True, sits=5.86),
    "c5": dict(aero="C5", title="Lockheed C-5M", span=222.8, length=247.8, chord=30.9,
               engines=4, engine_y=[-62.0, -40.0, 40.0, 62.0], base=72.9, track=27.0, height=14.0,
               pitch="tail", tail=0.7, tail_up=8.0, stiff=-1.0, gyration=(0.29, 0.33, 0.45)),
}


def number(text):
    text = text.replace("_", "").replace("std::f32::consts::PI", str(math.pi))
    if not re.fullmatch(r"[-0-9.e*/ ()]+", text):
        raise SystemExit(f"not a number: {text}")
    return float(eval(text))  # (digits and operators only)


class Fields(dict):
    __getattr__ = dict.__getitem__


def aero(name):
    """The `Aero` constant `name` of src/flight/modern.rs."""
    src = (ROOT / "src/flight/modern.rs").read_text()
    m = re.search(rf"pub const {name}: Aero = Aero \{{(.*?)\n    \}};", src, re.S)
    body = re.sub(r"//.*", "", m.group(1))
    a = Fields(rise=None, wing=None)
    body = re.sub(r"vtol: Some\(.*", "", body, flags=re.S)
    for part, key in [("DragRise::Supersonic", "rise"), ("SwingWing", "wing")]:
        inner = re.search(rf"{part} \{{(.*?)\}}", body, re.S)
        if inner:
            fields = re.findall(r"(\w+): ([^,(]+),", inner.group(1))
            a[key] = Fields((k, number(v)) for k, v in fields)
            body = body.replace(inner.group(0), "")
    for k, v in re.findall(r"(\w+): ([-0-9._]+),", body):
        a[k] = number(v)
    return a


def constant(name):
    src = (ROOT / "src/flight/modern.rs").read_text()
    return number(re.search(rf"const {name}: f32 = ([^;]+);", src).group(1))


def smooth(t):
    t = min(max(t, 0.0), 1.0)
    return t * t * (3.0 - 2.0 * t)


def wave_drag(rise, mach):
    """`DragRise::cd`."""
    if rise is None:
        if mach <= 0.85:
            return 0.0
        return 0.6 * (mach - 0.85) ** 2 + 4.0 * max(mach - 0.95, 0.0) ** 2
    if mach <= rise.peak_mach:
        return rise.peak * smooth((mach - rise.start) / (rise.peak_mach - rise.start))
    return rise.peak + (rise.supersonic - rise.peak) * smooth((mach - rise.peak_mach) / 0.5)


def swept(a):
    """The drag rise with the wings fully back (`Aero::swept`)."""
    w, r = a.wing, a.rise
    return Fields(start=r.start + w.drag_rise_later, peak_mach=r.peak_mach + w.drag_rise_later,
                  peak=r.peak * w.wave_drag, supersonic=r.supersonic * w.wave_drag)


def lift(slope, stall, stall_neg, alpha):
    """Linear to the stall, falling off to 60 % of its peak, and to nothing side on."""
    edge = stall if alpha > 0.0 else stall_neg
    if stall_neg <= alpha <= stall:
        return slope * alpha
    peak = abs(slope * edge)
    past = abs(alpha - edge)
    left = max(peak - 2.0 * past, 0.6 * peak)
    side = 1.0 - smooth((abs(alpha) - 0.8) / (math.pi / 2 - 0.8))
    return math.copysign(left * side, alpha)


ALPHAS = sorted({-1.571, -1.2, -0.9, -0.7, -0.5, -0.4, -0.3, -0.25, -0.2, -0.1, 0.0, 0.1, 0.2, 0.3,
                 0.35, 0.4, 0.45, 0.5, 0.55, 0.6, 0.65, 0.7, 0.8, 0.9, 1.0, 1.2, 1.4, 1.571})


def table(prop, rows):
    body = "\n".join(f"        {x:9.4f} {v:9.5f}" for x, v in rows)
    return (f"      <table>\n       <independentVar>{prop}</independentVar>\n       <tableData>\n"
            f"{body}\n       </tableData>\n      </table>\n")


def table2(row, column, columns, rows):
    head = " " * 18 + " ".join(f"{c:9.4f}" for c in columns)
    body = "\n".join(f"        {x:9.4f} " + " ".join(f"{v:9.5f}" for v in vs) for x, vs in rows)
    return (f"      <table>\n       <independentVar lookup=\"row\">{row}</independentVar>\n"
            f"       <independentVar lookup=\"column\">{column}</independentVar>\n"
            f"       <tableData>\n{head}\n{body}\n       </tableData>\n      </table>\n")


def value(v):
    return f"      <value> {v:.6g} </value>\n"


def prop(name):
    return f"      <property>{name}</property>\n"


BEHIND = {
    "force": prop("aero/qbar-psf") + prop("metrics/Sw-sqft"),
    "pitch": prop("aero/qbar-psf") + prop("metrics/Sw-sqft") + prop("metrics/cbarw-ft"),
    "turn": prop("aero/qbar-psf") + prop("metrics/Sw-sqft") + prop("metrics/bw-ft"),
}


def function(kind, name, about, *factors):
    return (f"   <function name=\"aero/coefficient/{name}\">\n    <description>{about}</description>\n"
            f"    <product>\n{BEHIND[kind]}{''.join(factors)}    </product>\n   </function>\n")


def axis(name, *functions):
    return f"  <axis name=\"{name}\">\n{''.join(functions)}  </axis>\n"


def aerodynamics(a, s):
    # --- lift
    slope, stall, neg = a.cl_alpha, a.alpha_stall, a.alpha_stall_neg
    at = sorted(set(ALPHAS) | {stall, neg, round(stall + a.alpha_flaps, 4)})
    clean = lambda x: lift(slope, stall, neg, x)
    # (The flaps steepen the slope and move the stall up.)
    steeper = slope + a.cl_flaps / (stall + a.alpha_flaps)
    flaps = lambda x: lift(steeper, stall + a.alpha_flaps, neg, x) - clean(x)
    alpha = "aero/alpha-rad"
    # The pitch control: what it lifts, and turns with its arm. (A canard lifts nose up.)
    kind = s["pitch"]
    lift_de = {"tail": 0.5, "elevon": 0.6, "canard": -0.3}[kind]
    turn_de = {"tail": -1.1, "elevon": -0.55, "canard": -0.7}[kind]
    damping = {"tail": -6.0, "elevon": -2.5, "canard": -3.0}[kind]
    if kind == "tail" and "tail" in s:
        more = s["tail"] / 0.32
        lift_de, turn_de, damping = lift_de * min(more, 2.0), turn_de * more, damping * more
    lifts = [
        function("force", "CLalpha", "Lift", table(alpha, [(x, clean(x)) for x in at])),
        function("force", "CLflap", "Lift of the flaps", prop("fcs/flap-pos-norm"),
                 table(alpha, [(x, flaps(x)) for x in at])),
        function("force", "CLde", "Lift of the pitch control", prop("fcs/elevator-pos-rad"),
                 value(lift_de)),
        function("force", "CLq", "Lift of pitching", prop("velocities/q-aero-rad_sec"),
                 prop("aero/ci2vel"), value(3.0)),
    ]
    if a.wing:
        back = lambda x: lift(a.wing.cl_alpha, stall, neg, x) - clean(x)
        lifts.append(function("force", "CLsweep", "Lift the wing loses swept back",
                              prop("fcs/wing-sweep-norm"), table(alpha, [(x, back(x)) for x in at])))

    # --- drag
    drags = [
        function("force", "CD0", "Drag without lift", value(a.cd0)),
        function("force", "CDi", "Induced drag", prop("aero/cl-squared"), value(a.cd_k)),
        function("force", "CDsep", "The flow separating in hard turns", value(a.cd_sep),
                 "      <pow>\n       <max>\n        <difference>\n"
                 "         <sqrt><property>aero/cl-squared</property></sqrt>\n"
                 f"         <value> {a.cl_sep} </value>\n"
                 # (The flaps' lift is not the wing's at its limit: counted, a take-off with
                 # them had more drag than the A-6 has thrust.)
                 "         <product>\n          <property>fcs/flap-pos-norm</property>\n"
                 f"          <value> {a.cl_flaps} </value>\n         </product>\n"
                 "        </difference>\n"
                 "        <value> 0 </value>\n       </max>\n       <value> 2 </value>\n      </pow>\n"),
        function("force", "CDstall", "Drag past the stall",
                 table(alpha, [(-1.571, 1.3), (-0.6, 0.35), (neg - 0.05, 0.0), (0.0, 0.0),
                               (stall, 0.0), (stall + 0.3, 0.45), (1.571, 1.3)])),
        function("force", "CDgear", "Drag of the gear", prop("gear/gear-pos-norm"),
                 value(a.cd_gear)),
        function("force", "CDflap", "Drag of the flaps", prop("fcs/flap-pos-norm"),
                 value(a.cd_flaps)),
        function("force", "CDsb", "Drag of the speed brake", prop("fcs/speedbrake-pos-norm"),
                 value(a.cd_speed_brake)),
        function("force", "CDbay", "Drag of the open bays", prop("fcs/bay-door-pos-norm"),
                 value(a.cd_bay)),
        function("force", "CDidle", "Spillage drag of the engines throttled back",
                 prop("fcs/idle-drag-norm"), value(a.cd_idle)),
        function("force", "CDbeta", "Drag of slipping",
                 table("aero/beta-rad", [(-1.571, 1.3), (-0.26, 0.05), (0, 0), (0.26, 0.05),
                                         (1.571, 1.3)])),
    ]
    machs = [0.0, 0.8] + [0.8 + 0.025 * i for i in range(1, 37)] + [2.0, 2.5]
    if a.wing:
        drags.append(function("force", "CDi_sweep", "Induced drag of the wing swept back",
                              prop("fcs/wing-sweep-norm"), prop("aero/cl-squared"),
                              value(a.wing.cd_k - a.cd_k)))
        back = swept(a)
        machs = sorted(set(machs) | {0.75, 0.775})
        # (Between, the rise is where the sweep has it, not half of each end's.)
        steps = [0.0, 0.25, 0.5, 0.75, 1.0]
        between = lambda t: Fields((k, a.rise[k] + (back[k] - a.rise[k]) * t) for k in a.rise)
        rows = [(m, [wave_drag(between(t), m) for t in steps]) for m in machs]
        rise = table2("velocities/mach", "fcs/wing-sweep-norm", steps, rows)
    else:
        rise = table("velocities/mach", [(m, wave_drag(a.rise, m)) for m in machs])
    drags.append(function("force", "CDmach", "Wave drag", rise))

    # --- side
    beta, rudder = prop("aero/beta-rad"), prop("fcs/rudder-pos-rad")
    per_b, per_c = prop("aero/bi2vel"), prop("aero/ci2vel")
    p, q, r = (prop(f"velocities/{x}-aero-rad_sec") for x in "pqr")
    sides = [
        function("force", "CYb", "Side force of slipping", beta, value(-a.cy_beta)),
        function("force", "CYdr", "Side force of the rudder", rudder, value(0.12)),
    ]

    # --- roll: the ailerons twice good for the rate the control laws ask for, at the speed
    # where they ask for all of it and slow.
    clp = -0.35
    full = constant("ROLL_Q_FULL")
    ail = 0.35
    need = max(rate * s["span"] / (2.0 * math.sqrt(2.0 * qbar / 0.0023769)) for rate, qbar in
               [(a.roll_rate, full), (a.roll_rate * 0.25, 50.0)])
    clda = 2.0 * need * -clp / ail
    near = min(0.3, stall - 0.05)
    fade = [(-1.571, 0.2), (-0.5, 0.6), (-0.3, 1.0), (0.0, 1.0), (near, 1.0), (stall, 0.75),
            (0.8, 0.4), (1.571, 0.2)]
    aileron = prop("fcs/aileron-pos-rad")
    rolls = [
        function("turn", "Clb", "Dihedral effect", beta, value(-0.06)),
        function("turn", "Clp", "Roll damping", p, per_b,
                 table(alpha, [(-1.571, -0.1), (-0.5, -0.2), (0.0, clp), (near, clp), (stall, -0.2),
                               (1.571, -0.1)])),
        function("turn", "Clr", "Roll of yawing", r, per_b, value(0.1)),
        function("turn", "Clda", "Ailerons", aileron, value(clda), table(alpha, fade)),
        function("turn", "Cldr", "Roll of the rudder", rudder, value(0.01)),
    ]

    # --- pitch: about neutral slow, stable past the speed of sound (the centre of lift goes aft),
    # the nose dropping past the stall.
    stiff = s.get("stiff", -0.05)
    drop = lambda x: stiff * x - 0.6 * max(x - stall, 0.0) - 0.6 * min(x - neg, 0.0)
    power = [(0.0, 1.0), (0.85, 1.0), (1.1, 0.8), (1.6, 0.6), (2.5, 0.45)]
    pitches = [
        function("pitch", "Cmalpha", "Pitch stiffness",
                 table(alpha, [(x, drop(x)) for x in sorted({-1.571, neg, 0.0, stall, 1.571})])),
        function("pitch", "CmalphaM", "The centre of lift aft past the speed of sound",
                 prop(alpha), table("velocities/mach", [(0.0, 0.0), (0.85, 0.0), (1.1, -0.3),
                                                        (1.6, -0.4), (2.5, -0.4)])),
        *([function("pitch", "Cmsweep", "The centre of lift aft with the wing",
                    prop(alpha), prop("fcs/wing-sweep-norm"), value(-0.2))]
          if a.wing and "stiff" in s else []),
        function("pitch", "Cmde", "Pitch control", prop("fcs/elevator-pos-rad"), value(turn_de),
                 table("velocities/mach", power)),
        function("pitch", "Cmq", "Pitch damping", q, per_c, value(damping)),
        function("pitch", "Cmadot", "Pitch damping of the angle of attack's change",
                 prop("aero/alphadot-rad_sec"), per_c, value(damping * 0.25)),
    ]

    # --- yaw
    yaws = [
        function("turn", "Cnb", "Weathercock stability", beta,
                 table(alpha, [(-1.571, 0.02), (-0.4, 0.08), (0.0, 0.12), (0.35, 0.09),
                               (0.7, 0.03), (1.571, 0.02)])),
        function("turn", "Cnp", "Yaw of rolling", p, per_b, value(-0.03)),
        function("turn", "Cnr", "Yaw damping", r, per_b, value(-0.35)),
        function("turn", "Cnda", "Adverse yaw", aileron, value(-0.05 * clda)),
        function("turn", "Cndr", "Rudder", rudder, value(-0.12),
                 table(alpha, [(-0.6, 0.6), (-0.3, 1.0), (0.35, 1.0), (0.7, 0.6), (1.571, 0.2)])),
    ]
    return (" <aerodynamics>\n" + axis("DRAG", *drags) + axis("SIDE", *sides) + axis("LIFT", *lifts)
            + axis("ROLL", *rolls) + axis("PITCH", *pitches) + axis("YAW", *yaws)
            + " </aerodynamics>\n")


def place(x, y, z, indent="    "):
    """A place ahead of, right of and above the centre of gravity (ft)."""
    return (f"{indent}<location unit=\"IN\">\n{indent} <x> {-12 * x:.1f} </x>\n"
            f"{indent} <y> {12 * y:.1f} </y>\n{indent} <z> {12 * z:.1f} </z>\n{indent}</location>\n")


def contact(name, at, spring, damping, wheel=None):
    kind = "BOGEY" if wheel else "STRUCTURE"
    friction = (0.8, 0.5, 0.02) if wheel else (0.2, 0.2, 0.2)
    s = f"  <contact type=\"{kind}\" name=\"{name}\">\n" + place(*at, indent="   ")
    for tag, f in zip(("static", "dynamic", "rolling"), friction):
        s += f"   <{tag}_friction> {f} </{tag}_friction>\n"
    s += f"   <spring_coeff unit=\"LBS/FT\"> {spring:.0f} </spring_coeff>\n"
    s += f"   <damping_coeff unit=\"LBS/FT/SEC\"> {damping:.0f} </damping_coeff>\n"
    if wheel:
        steer, brake = wheel
        s += (f"   <max_steer unit=\"DEG\"> {steer} </max_steer>\n"
              f"   <brake_group> {brake} </brake_group>\n   <retractable>1</retractable>\n")
    return s + "  </contact>\n"


def ground(s, weight):
    base, track, height = s["base"], s["track"], s["height"]
    # An eighth of the weight on the nose wheel; the struts pressed in so that it stands level.
    behind = base / 8.0
    ahead = base - behind
    nose_k, main_k = 1.0 * weight, 1.3 * weight
    if s.get("nozzles"):
        # (All pressed in alike: rising off its nozzles it keeps its attitude.)
        nose_k, main_k = weight / 8.0 / 0.3, weight * 7.0 / 16.0 / 0.3
    nose = height + weight / 8.0 / nose_k
    main = height + weight * 7.0 / 8.0 / (2.0 * main_k)
    tip, half = s["length"] * 0.5, s["span"] / 2.0
    body = [("NOSE", (tip, 0, -0.5)), ("BELLY_FRONT", (tip * 0.4, 0, -2.5)),
            ("BELLY_LEFT", (-tip * 0.3, -2.5, -2.5)), ("BELLY_RIGHT", (-tip * 0.3, 2.5, -2.5)),
            ("TAIL", (-tip * 0.9, 0, s.get("tail_up", -0.5))), ("LEFT_TIP", (-3, -half, 0)),
            ("RIGHT_TIP", (-3, half, 0)), ("FIN", (-tip * 0.8, 0, 8.0))]
    # (Nose up by `sits`, the wheels are where they stand on the ground then.)
    lean = math.radians(s.get("sits", 0.0))

    def tilted(x, y, z):
        return (x * math.cos(lean) + z * math.sin(lean), y,
                z * math.cos(lean) - x * math.sin(lean))

    out = contact("NOSE_LG", tilted(ahead, 0, -nose), nose_k, 0.2 * nose_k, (80, "NOSE"))
    for name, side, brake in [("LEFT_MLG", -1, "LEFT"), ("RIGHT_MLG", 1, "RIGHT")]:
        at = tilted(-behind, side * track / 2, -main)
        out += contact(name, at, main_k, 0.2 * main_k, (0, brake))
    for name, at in body:
        out += contact(name, at, 0.5 * weight, 0.1 * weight)
    return f" <ground_reactions>\n{out} </ground_reactions>\n"


def aircraft(name, s, a):
    weight, dry = a.ref_weight, a.dry_weight
    area = weight / a.wing_loading
    span, length = s["span"], s["length"]
    # (Those of fighters if not given.)
    kx, ky, kz = s.get("gyration", (0.23, 0.37, 0.44))
    mass = (dry + weight) / 2.0 / G
    ixx = mass * (kx * span / 2) ** 2
    iyy = mass * (ky * length / 2) ** 2
    izz = mass * (kz * (span + length) / 4) ** 2
    engines = ""
    for i in range(s["engines"]):
        y = s["engine_y"]
        y = y[i] if isinstance(y, list) else 0.0 if s["engines"] == 1 else y * (2 * i - 1)
        x = 0.0 if s.get("nozzles") else -length * 0.4 if s["engines"] < 3 else 0.0
        engines += (f"  <engine file=\"{name}_engine\">\n   <feed>0</feed>\n"
                    "   <thruster file=\"direct\">\n" + place(x, y, 0)
                    + "   </thruster>\n  </engine>\n")
    return f"""<?xml version="1.0"?>
<!-- Written by tools/flight/make_aircraft.py: change it there. -->
<fdm_config name="{s['title']}" version="2.0" release="PRODUCTION">
 <fileheader>
  <author> Stealth Mission 89 </author>
  <license licenseName="CC BY-NC-SA 4.0" licenseURL="https://creativecommons.org/licenses/by-nc-sa/4.0/"/>
  <description> {s['title']}: performance from the game's figures, stability and control from textbook estimates </description>
 </fileheader>

 <metrics>
  <wingarea unit="FT2"> {area:.1f} </wingarea>
  <wingspan unit="FT"> {span} </wingspan>
  <chord unit="FT"> {s['chord']} </chord>
  <location name="AERORP" unit="IN"> <x> 0 </x> <y> 0 </y> <z> 0 </z> </location>
 </metrics>

 <mass_balance>
  <ixx unit="SLUG*FT2"> {ixx:.0f} </ixx>
  <iyy unit="SLUG*FT2"> {iyy:.0f} </iyy>
  <izz unit="SLUG*FT2"> {izz:.0f} </izz>
  <emptywt unit="LBS"> {dry:.0f} </emptywt>
  <location name="CG" unit="IN"> <x> 0 </x> <y> 0 </y> <z> 0 </z> </location>
 </mass_balance>

{ground(s, (dry + weight) / 2.0)}
 <propulsion>
{engines}  <tank type="FUEL">
{place(0, 0, 0, "   ")}   <capacity unit="LBS"> {weight - dry:.0f} </capacity>
   <contents unit="LBS"> {weight - dry:.0f} </contents>
  </tank>
 </propulsion>

{aerodynamics(a, s)}</fdm_config>
"""


def engine(name, s, a):
    n = s["engines"]
    lapse = THRUST_LAPSE
    mil = a.thrust_ratio * a.ref_weight / n
    ab = max(a.ab_thrust_ratio - a.thrust_ratio, 0.0) * a.ref_weight / n
    heights = [-5000] + list(range(0, 65000, 5000))

    def sigma(h):
        if h < 36089.0:
            return (1.0 - 6.8756e-6 * h) ** 4.2559
        return 0.2971 * math.exp(-(h - 36089.0) / 20806.0)

    def factors(of, whole):
        rows = [(m, [of(m) * sigma(h) ** lapse / whole for h in heights])
                for m in [0.0, 0.5, 1.0, 1.5, 2.0, 2.5]]
        return table2("velocities/mach", "atmosphere/density-altitude", heights, rows)

    dry = lambda m: mil * (1.0 + a.thrust_mach * min(m, 2.0))
    wet = lambda m: dry(m) + ab * (1.0 + a.ab_thrust_mach * min(m, 2.0))
    aug = "" if ab == 0 else ("  <function name=\"AugThrust\">\n" + factors(wet, mil + ab)
                              + "  </function>\n")
    return f"""<?xml version="1.0"?>
<!-- Written by tools/flight/make_aircraft.py: change it there. -->
<turbine_engine name="{s['title']} engine">
  <milthrust unit="LBS"> {mil:.0f} </milthrust>
  <maxthrust unit="LBS"> {mil + ab:.0f} </maxthrust>
  <function name="MilThrust">
{factors(dry, mil)}  </function>
{aug}</turbine_engine>
"""


def main():
    names = sys.argv[1:] or AIRCRAFT
    for name in names:
        s = AIRCRAFT[name]
        a = aero(s["aero"])
        (OUT / f"{name}.xml").write_text(aircraft(name, s, a))
        (OUT / f"{name}_engine.xml").write_text(engine(name, s, a))
        print(name)


if __name__ == "__main__":
    main()
