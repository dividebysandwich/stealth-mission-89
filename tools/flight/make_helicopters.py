#!/usr/bin/env python3
"""Writes the flight model files (JSBSim's XML) of the helicopters.

    python3 -I tools/flight/make_helicopters.py [JSBSIM_CHECKOUT]

The rotors have the real ones' size, speed, blades and twist, and the airframes the real ones'
weights, engines and wheels, as far as they are published (the UH-60's from NASA CR-166309);
what isn't is worked out from the usual shares. The fuselages' drag and the speed the retreating
blade stalls at are the game's own (the `Rotor` constants in src/flight/heli.rs), so that they are
as fast as they have always been.

The AH-1Z is JSBSim's AH-1S (needs the checkout; left alone without one) with four blades and the
Zulu's size, weight and engines; what is changed is said in its header.

Writes assets/fdm/<name>.xml, _engine.xml, _rotor.xml and _tail.xml. Commit what it writes.
"""

import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/flight"))
from make_aircraft import OUT, axis, contact, number, place, prop, value  # noqa: E402

G = 32.174
RHO = 0.0023769
KNOT = 27.0 / 16.0

# lbs without and of fuel, engine horsepower (all of them); the main rotor: diameter (ft), blades,
# chord (ft), rpm, twist (rad), hinge offset (ft), a blade's flapping inertia (slug ft^2) and mass
# moment (slug ft), height of the hub over the centre of gravity (ft); the tail rotor's diameter,
# blades, chord, rpm, and how far behind and above the centre of gravity it is; the inertias
# (slug ft^2); how high the centre of gravity stands (ft); the wheels (ahead, right of the centre of
# gravity; those behind on the centre line caster), or skids; the lowest of the tail and the nose.
HELICOPTERS = {
    "uh60": dict(
        drag=1.3, rotor="UH60", title="Sikorsky UH-60A", dry=14500, fuel=2400, power=3120,
        main=(53.66, 4, 1.73, 258.0, -0.314, 1.25, 1512.0, 86.7, 6.0),
        tail=(11.0, 4, 0.81, 1190.0, 32.5, 6.4), inertia=(5630, 40000, 37200), height=6.0,
        wheels=[(4.9, -4.45), (4.9, 4.45), (-24.1, 0.0)], length=50.0),
    "mh60r": dict(
        drag=1.3, rotor="MH60R", title="Sikorsky MH-60R", dry=16800, fuel=4000, power=3800,
        main=(53.66, 4, 1.73, 258.0, -0.314, 1.25, 1512.0, 86.7, 6.0),
        tail=(11.0, 4, 0.81, 1190.0, 32.5, 6.4), inertia=(6800, 46000, 43000), height=6.0,
        wheels=[(4.9, -4.45), (4.9, 4.45), (-11.0, 0.0)], length=50.0),
    "ah64": dict(
        drag=1.35, rotor="AH64", title="Boeing AH-64D", dry=14800, fuel=2500, power=3700,
        main=(48.0, 4, 1.75, 289.0, -0.157, 0.92, 950.0, 65.0, 6.5),
        tail=(9.17, 4, 0.83, 1411.0, 29.7, 3.5), inertia=(6200, 34000, 32000), height=6.0,
        wheels=[(3.5, -3.35), (3.5, 3.35), (-31.3, 0.0)], length=49.0),
    "rah66": dict(
        drag=1.02, rotor="RAH66", title="Boeing-Sikorsky RAH-66", dry=10600, fuel=2600, power=3130,
        # (Its fan in the fin.)
        main=(39.0, 5, 1.2, 355.0, -0.175, 1.7, 420.0, 36.0, 5.5),
        tail=(4.5, 8, 0.55, 3400.0, 23.0, 2.5), inertia=(3600, 24000, 22500), height=5.5,
        wheels=[(3.0, -3.7), (3.0, 3.7), (-20.0, 0.0)], length=43.0),
    "oh58": dict(
        drag=1.32, rotor="OH58", title="Bell OH-58D", dry=4700, fuel=750, power=850,
        main=(35.0, 4, 0.79, 395.0, -0.166, 1.3, 145.0, 13.0, 5.5),
        tail=(5.42, 2, 0.53, 2381.0, 19.9, 2.0), inertia=(1100, 4300, 3700), height=4.6,
        skids=(3.0, 3.6, 3.15), length=33.0),
    "ch47": dict(
        drag=0.82, rotor="CH47", title="Boeing CH-47F", dry=27000, fuel=6800, power=7000,
        # Two rotors: how far ahead and above the hubs are.
        main=(60.0, 3, 2.667, 225.0, -0.2, 0.67, 2700.0, 145.0, None),
        tandem=[(20.0, 7.0), (-19.0, 11.7)], inertia=(37200, 202000, 190000), height=7.5,
        wheels=[(10.5, -5.3), (10.5, 5.3), (-11.9, -5.6), (-11.9, 5.6)], length=51.0),
}


def rotor_constant(name):
    """The `Rotor` constant `name` of src/flight/heli.rs, with those it is based on."""
    src = (ROOT / "src/flight/heli.rs").read_text()
    body = re.search(rf"pub const {name}: Rotor = Rotor \{{(.*?)\n    \}};", src, re.S).group(1)
    body = re.sub(r"//.*", "", body)
    base = re.search(r"\.\.Rotor::(\w+)", body)
    r = rotor_constant(base.group(1)) if base else {}
    for k, v in re.findall(r"(\w+): ([-0-9.e]+),", body):
        r[k] = number(v)
    for k, v in re.findall(r"(\w+): Some\(([-0-9.e]+)\),", body):
        r[k] = number(v)
    for k, vs in re.findall(r"(\w+): (?:Vec3::new)?\(([^()]*)\),", body):
        r[k] = [number(v) for v in vs.split(",")]
    return r


def hover(thrust, main, slope=5.73):
    """The torque (ft lbs), blade loading and tip speed hovering (`Rotor::hover`)."""
    radius, blades, chord, rpm = main[0] / 2, *main[1:4]
    tip = rpm / 60 * 2 * math.pi * radius
    area = blades * chord * radius
    load = thrust / (RHO * area * tip * tip)
    inflow = math.sqrt(load * area / (math.pi * radius ** 2) / 2)
    drag = 0.009 + 0.3 * (6 * load / slope) ** 2
    return RHO * area * drag * tip ** 2 * radius / 8 + thrust * inflow * radius, load, tip


def tag(name, v, unit=None):
    return f"  <{name}{f' unit=\"{unit}\"' if unit else ''}> {v:.6g} </{name}>\n"


def rotor_file(title, s, main, r, load, tip, height):
    """The main rotor: its data, JSBSim's ground effect made as strong as the game's, and the
    retreating blade's stall (not JSBSim's: only the game reads it)."""
    _, blades, chord, rpm, twist, hinge, flapping, mass, _ = main
    lock = 5.73 * chord * (main[0] / 2) ** 4 / flapping * RHO
    lag = 16 / (lock * rpm / 60 * 2 * math.pi)
    # What the inflow is left with near the ground, by how much the thrust gains; JSBSim takes a
    # little off at each step.
    left = 1 - r["ge_gain"] / 0.65
    old = math.exp(-1 / 120 / lag)
    x = (1 - old) * (1 - left) / (1 - old + left * old)
    fade = math.log(20) / r["ge_height"]
    lo, hi = (k * KNOT / tip for k in r["stall_knots"])
    stall = s.get("stall", (1.0, 1.0))
    out = tag("diameter", main[0], "FT") + tag("numblades", blades) + tag("gearratio", 1.0)
    out += tag("nominalrpm", rpm) + tag("maxrpm", rpm * 1.25) + tag("chord", chord, "FT")
    out += tag("liftcurveslope", 5.73) + tag("twist", twist)
    out += tag("flappingmoment", flapping, "SLUG*FT2") + tag("massmoment", mass)
    out += tag("polarmoment", 1.1 * flapping * blades, "SLUG*FT2")
    out += tag("tiplossfactor", 1.0) + tag("inflowlag", lag) + tag("hingeoffset", hinge, "FT")
    out += tag("groundeffectexp", fade)
    out += tag("groundeffectshift", -math.log(x) / fade - height, "FT")
    out += "  <retreatingstall>\n"
    out += tag("start", lo * stall[0]) + tag("full", hi * stall[1]) + tag("loading", load)
    out += tag("loss", r["stall_loss"]) + tag("back", 0.05) + tag("side", 0.01)
    out += "  </retreatingstall>\n"
    return f'{HEAD}<rotor name="{title} main rotor">\n{out}</rotor>\n'


def tail_file(title, main, tail):
    d, blades, chord, rpm = tail[:4]
    flapping = 0.57 * chord ** 2 * (d / 2 * 0.95) ** 2 * 0.3
    out = tag("diameter", d, "FT") + tag("numblades", blades) + tag("gearratio", main[3] / rpm)
    out += tag("nominalrpm", rpm) + tag("chord", chord, "FT") + tag("liftcurveslope", 5.73)
    out += tag("twist", 0.0) + tag("flappingmoment", flapping, "SLUG*FT2")
    out += tag("inflowlag", 0.05) + tag("hingeoffset", 0.02, "FT")
    out += "  <ExternalRPM> 0 </ExternalRPM>\n  <controlmap> TAIL </controlmap>\n"
    return f'{HEAD}<rotor name="{title} tail rotor">\n{out}</rotor>\n'


HEAD = ('<?xml version="1.0"?>\n<!-- Written by tools/flight/make_helicopters.py: change it there.'
        " -->\n")


def engine_file(title, power):
    return (f'{HEAD}<!-- JSBSim has no turboshaft engine: as in its AH-1S, a plain source of power.'
            f' -->\n<electric_engine name="{title} engines">\n{tag("power", power, "HP")}'
            "</electric_engine>\n")


def mount(name, thruster, at, orient, sense):
    r, p, y = orient
    return (f'  <engine file="{name}_engine">\n   <thruster file="{thruster}">\n' + place(*at)
            + f'    <orient unit="DEG"> <roll> {r:.3f} </roll> <pitch> {p:.3f} </pitch>'
            f" <yaw> {y:.3f} </yaw> </orient>\n    <sense> {sense} </sense>\n"
            "   </thruster>\n  </engine>\n")


def mast(left):
    """A mast leaning to the left (rad)."""
    if left == 0.0:
        return (0.0, 90.0, 0.0)
    # (Turned about the upright by both the roll and the yaw it faces ahead again.)
    side = -90.0 if left > 0 else 90.0
    return (side, 90.0 - abs(math.degrees(left)), side)


def ground(s, weight):
    """Every wheel pressed in as far under the weight, so that it stands and lifts off level."""
    height, sunk = s["height"], 0.3
    out = ""
    if "skids" in s:
        ahead, behind, side = s["skids"]
        points = [(ahead, -side), (ahead, side), (-behind, -side), (-behind, side)]
    else:
        points = s["wheels"]
    front = [p for p in points if p[0] > 0]
    back = [p for p in points if p[0] < 0]
    share = -back[0][0] / (front[0][0] - back[0][0])
    for i, (x, y) in enumerate(points):
        load = weight * (share / len(front) if x > 0 else (1 - share) / len(back))
        k = load / sunk
        where = (x, y, -height - sunk)
        # (A lone tail wheel turns any way.)
        steer = 360 if y == 0.0 else 0
        brake = "LEFT" if y < 0 else "RIGHT" if y > 0 and x > 0 else "NONE"
        c = contact(f"GEAR_{i}", where, k, 0.16 * k, (steer, brake))
        if "skids" in s:
            c = re.sub(r"<(\w+)_friction> \S+ <", lambda m: f"<{m[1]}_friction> "
                       + {"static": "0.6", "dynamic": "0.45", "rolling": "0.45"}[m[1]] + " <", c)
        if s["rotor"] != "RAH66":
            c = c.replace("   <retractable>1</retractable>\n", "")
        out += c
    tip = s["length"] / 2
    for name, at in [("NOSE", (tip * 0.55, 0, -height * 0.45)), ("BELLY_LEFT", (0, -3, -height * 0.6)),
                     ("BELLY_RIGHT", (0, 3, -height * 0.6)), ("TAIL", (-tip * 1.15, 0, 0.0))]:
        out += contact(name, at, 0.5 * weight, 0.1 * weight)
    return f" <ground_reactions>\n{out} </ground_reactions>\n"


def aerodynamics(s, r, mass):
    """The fuselage: drag along and across it, a fin and a tailplane."""
    ixx, iyy, izz = s["inertia"]
    half = value(0.5)
    rho = prop("atmosphere/rho-slugs_ft3")
    u, v, w, vt = (prop(f"velocities/{x}-fps") for x in ("u-aero", "v-aero", "w-aero", "vt"))
    q, rr = prop("velocities/q-aero-rad_sec"), prop("velocities/r-aero-rad_sec")

    def force(name, about, *factors):
        return (f'   <function name="aero/force/{name}">\n    <description>{about}</description>\n'
                f"    <product>\n{half}{rho}{''.join(factors)}    </product>\n   </function>\n")

    # What the game's figures have it lose along each axis, as flat plates (ft^2).
    side, _, ahead = r["drag"]
    plate = lambda per_ft: 2 * per_ft * mass / RHO * s.get("drag", 1.0)
    # (And by the speed. `drag`: what the rotor's own, tilted into the wind, leaves the rest to do.)
    per_speed = r["drag_linear"] * mass * s.get("drag", 1.0) / (0.5 * RHO)
    disc = math.pi * (s["main"][0] / 2) ** 2
    absolute = lambda x: f"      <abs>\n {x}      </abs>\n"
    drag = lambda name, about, x, area: (
        force(name, about, x, absolute(x), value(-area))
        + force(name + "_slow", "The same, by the speed", x, value(-per_speed)))
    arm = s["tail"][4] if "tail" in s else 20.0
    fin = r["weathervane"] * izz / (0.5 * RHO * 200.0)
    plane = s.get("tailplane", 0.002) * disc * arm * 3.0
    gear = prop("gear/gear-pos-norm") if r.get("retract_gear") else ""
    return (" <aerodynamics>\n"
            + axis("X", drag("Xu", "Drag", u, plate(ahead)),
                   *([force("Xgear", "Drag of the wheels", gear, u, absolute(u),
                            value(-0.12 * plate(ahead)))] if gear else []))
            + axis("Y", drag("Yv", "Drag sideways", v, plate(side)),
                   force("Yfin", "Side force of the fin", vt, v, value(-fin / arm)))
            + axis("Z", force("Zw", "Drag up and down", w, absolute(w), value(-0.06 * disc)))
            + axis("ROLL")
            + axis("PITCH", force("Mw", "Tailplane", vt, w, value(-plane)),
                   force("Mq", "Tailplane, pitching", vt, q, value(-plane * arm)))
            + axis("YAW", force("Nv", "Fin", vt, v, value(fin)),
                   force("Nr", "Fin, yawing", vt, rr, value(-fin * arm)))
            + " </aerodynamics>\n")


def aircraft(name, s):
    r = rotor_constant(s["rotor"])
    main = s["main"]
    weight = s["dry"] + s["fuel"]
    ixx, iyy, izz = s["inertia"]
    files = {}
    if "tandem" in s:
        _, load, tip = hover(weight / 2, main)
        engines = ""
        for (x, z), sense in zip(s["tandem"], (1, -1)):
            engines += mount(name, f"{name}_rotor", (x, 0, z), mast(0.0), sense)
        # (Where the thrust of both alike holds it.)
        files[f"{name}_engine"] = engine_file(s["title"], s["power"] / 2)
    else:
        torque, load, tip = hover(weight, main)
        arm, up = s["tail"][4:]
        # The mast leans against the tail rotor's push: it hovers level.
        left = torque / arm / weight
        engines = (mount(name, f"{name}_rotor", (0, 0, main[8]), mast(left), 1)
                   + mount(name, f"{name}_tail", (-arm, 1.0, up), (0.0, 0.0, 90.0), 1))
        files[f"{name}_engine"] = engine_file(s["title"], s["power"])
        files[f"{name}_tail"] = tail_file(s["title"], main, s["tail"])
    files[f"{name}_rotor"] = rotor_file(s["title"], s, main, r, load, tip, s["height"])
    files[name] = f"""{HEAD}<fdm_config name="{s['title']}" version="2.0" release="PRODUCTION">
 <fileheader>
  <author> Stealth Mission 89 </author>
  <license licenseName="CC BY-NC-SA 4.0" licenseURL="https://creativecommons.org/licenses/by-nc-sa/4.0/"/>
  <description> {s['title']}: published sizes and weights, the game's drag, textbook estimates for the rest </description>
 </fileheader>

 <metrics>
  <wingarea unit="FT2"> 1 </wingarea>
  <wingspan unit="FT"> {main[0]} </wingspan>
  <chord unit="FT"> 1 </chord>
  <location name="AERORP" unit="IN"> <x> 0 </x> <y> 0 </y> <z> 0 </z> </location>
 </metrics>

 <mass_balance>
  <ixx unit="SLUG*FT2"> {ixx} </ixx>
  <iyy unit="SLUG*FT2"> {iyy} </iyy>
  <izz unit="SLUG*FT2"> {izz} </izz>
  <emptywt unit="LBS"> {s['dry']} </emptywt>
  <location name="CG" unit="IN"> <x> 0 </x> <y> 0 </y> <z> 0 </z> </location>
 </mass_balance>

{ground(s, s['dry'] + s['fuel'] / 2)}
 <propulsion>
{engines}  <tank type="FUEL">
{place(0, 0, 0, "   ")}   <capacity unit="LBS"> {s['fuel']} </capacity>
   <contents unit="LBS"> {s['fuel']} </contents>
  </tank>
 </propulsion>

{aerodynamics(s, r, weight / G)}</fdm_config>
"""
    return files


def ah1z(checkout):
    """JSBSim's AH-1S as an AH-1Z."""
    read = lambda path: (checkout / path).read_text(errors="replace").replace("\r", "")
    s = dict(rotor="AH1Z", height=6.6, length=45.0, skids=(5.4, 5.0, 3.65))
    r = rotor_constant("AH1Z")
    dry, fuel = 12800, 2600
    weight = dry + fuel
    # Diameter, blades, chord, rpm, twist, hinge offset, and the AH-1S's blade inertia and moment
    # by the radius.
    grow = 24.0 / 22.0
    main = (48.0, 4, 2.083, 290.0, -0.175, 2.8, 1382.0 * grow ** 2 * 0.62,
            85.0 * grow * 0.62, 6.5)
    torque, load, tip = hover(weight, main, 6.0)
    arm = 27.05
    text = read("aircraft/ah1s/ah1s.xml")
    for t in ("flight_control", "system"):
        text = re.sub(rf"\n\s*<{t}\b[^>]*/>", "", text)
        text = re.sub(rf"\n  <{t}\b[^>]*>.*?\n  </{t}>", "", text, flags=re.S)
    # The tailplane that goes with the cyclic was in the control system: it is with the
    # aerodynamics now, the downwash without its delay.
    var = re.search(r'<fcs_function name="fcs/var-incidence-ht-rad">.*?</fcs_function>',
                    read("aircraft/ah1s/ah1s.xml"), re.S).group(0)
    var = var.replace("fcs_function", "function")
    text = text.replace("<aerodynamics>", f"<aerodynamics>\n    {var}\n", 1)
    text = re.sub(r"aero/(theta|phi)-downwash-delayed-rad", r"propulsion/engine/\1-downwash-rad", text)

    def put(pattern, new):
        nonlocal text
        text, n = re.subn(pattern, lambda m: m[1] + new + m[2], text, count=1, flags=re.S)
        assert n == 1, pattern

    put(r'(<fdm_config name=")[^"]*(")', "Bell AH-1Z")
    put(r'(<wingarea unit="FT2">)[^<]*(<)', " 28.0 ")
    # (Set for a fuselage that flies fast further nose down, or it is held down.)
    put(r'(<wing_incidence unit="DEG">)[^<]*(<)', " 15.0 ")
    put(r'(aero/force/L0_fus">.*?<value>)[^<]*(<)', " 0.0 ")
    put(r'(<wingspan unit="FT">)[^<]*(<)', " 14.6 ")
    put(r'(<chord unit="FT">)[^<]*(<)', " 1.92 ")
    put(r'(<htailarea unit="FT2">)[^<]*(<)', " 18.0 ")
    for i, v in (("ixx", 4600), ("iyy", 27000), ("izz", 24500)):
        put(rf'(<{i} unit="SLUG\*FT2">)[^<]*(<)', f" {v} ")
    put(r'(<emptywt unit="LBS">)[^<]*(<)', f" {dry} ")
    put(r'(<location name="CG" unit="IN">\s*<x>)[^<]*(<)', " 176.0 ")
    skids = ground(s, dry + fuel / 2)
    # (Its places are from the centre of gravity: into the AH-1S's structure.)
    skids = re.sub(r"<x> (\S+) </x>", lambda m: f"<x> {float(m[1]) + 176:.1f} </x>", skids)
    skids = re.sub(r"<z> (\S+) </z>", lambda m: f"<z> {float(m[1]) + 75:.1f} </z>", skids)
    text, n = re.subn(r"\n  <ground_reactions>.*?</ground_reactions>\n", lambda _: "\n" + skids,
                      text, flags=re.S)
    assert n == 1
    text = re.sub(r"\s*<feed>\d</feed>", "", text)
    text = text.replace("electric_1500hp", "ah1z_engine").replace("electric_1hp_dummy", "ah1z_engine")
    text = text.replace('"ah1s_rotor"', '"ah1z_rotor"').replace('"ah1s_tail_rotor"', '"ah1z_tail"')
    roll, pitch, yaw = mast(torque / arm / weight)
    put(r'("ah1z_rotor">.*?<roll>)[^<]*(<)', f" {roll:.3f} ")
    put(r'("ah1z_rotor">.*?<pitch>)[^<]*(<)', f" {pitch:.3f} ")
    put(r'("ah1z_rotor">.*?<yaw>)[^<]*(<)', f" {yaw:.3f} ")
    # (The thrust right through the centre of gravity, the hub of the taller mast.)
    put(r'("ah1z_rotor">.*?<z>)[^<]*(<)', " 156.0 ")
    text = re.sub(r'<capacity unit="LBS">[^<]*<', f'<capacity unit="LBS"> {fuel / 2:.0f} <', text)
    radius, disc = 24.0, math.pi * 24.0 ** 2
    solidity = main[1] * main[2] / math.pi / radius
    for name, v in [("metrics/rotor/R-ft", radius), ("metrics/rotor/Area-ft2", disc),
                    ("metrics/rotor/solidity", solidity), ("aero/ref/area-ft2", solidity * disc),
                    ("aero/ref/volume-ft3", solidity * disc * radius), ("aero/ref/vtip-fps", tip)]:
        put(rf'(<property value=")[^"]*(">\s*{name})', f"{v:.4f}")
    # By the smaller share of its bigger rotor's blades: as much drag as the game's figures.
    plate = 2 * r["drag"][2] * weight / G / RHO * 2.8
    put(r'(<property value=")[^"]*(">\s*aero/coefficient/CD0_fus)', f"{plate / (solidity * disc):.4f}")
    put(r'(<property value=")[^"]*(">\s*aero/setup/Nr_limiter)', "0")
    note = """
    <note> Changed for Stealth Mission 89 (2026-12): a four-blade rotor of 48 ft, the AH-1Z's
      weights, inertias, engines, skids and wing; the mast leans to the left so that it hovers
      level; no control system (the game's is used), the tailplane's incidence and the downwash
      worked out with the aerodynamics; the wing set further nose up and no lift of the
      fuselage flying level; the fuselage's drag by the game's figures. Written by
      tools/flight/make_helicopters.py: change it there. </note>
"""
    text = text.replace("  </fileheader>", note + "  </fileheader>", 1)

    rotor = read("aircraft/ah1s/Engines/ah1s_rotor.xml")
    lo, hi = (k * KNOT / tip for k in r["stall_knots"])
    new = dict(diameter=main[0], numblades=main[1], gearratio=1.0, nominalrpm=main[3],
               chord=main[2], flappingmoment=main[6], massmoment=main[7],
               polarmoment=1.1 * main[6] * main[1], hingeoffset=main[5], inflowlag=0.07)
    for k, v in new.items():
        rotor, n = re.subn(rf"(<{k}\b[^>]*>)[^<]*<", lambda m: f"{m[1]} {v:.6g} <", rotor)
        assert n == 1, k
    rotor = re.sub(r"</(hingeoffset|nominalrpm|flappingmoment|massmoment)>\s*<!--.*?-->",
                   r"</\1>", rotor)
    stall = "  <!-- Read by Stealth Mission 89 only. -->\n  <retreatingstall>\n" + "".join(
        "  " + tag(k, v) for k, v in dict(start=lo, full=hi, loading=load, loss=r["stall_loss"],
                                        back=0.05, side=0.01).items()) + "  </retreatingstall>\n"
    rotor = rotor.replace("</rotor>", tag("maxrpm", main[3] * 1.25) + stall + "</rotor>")
    said = ("<!-- JSBSim's AH-1S rotor (GPL, by Thomas Kreitler) with the AH-1Z's four blades and "
            "size.\n     Written by tools/flight/make_helicopters.py: change it there. -->\n")
    rotor = rotor.replace('<rotor name="ah1s_rotor">', said + '<rotor name="ah1z_rotor">')
    tail = (9.75, 4, 0.7, 1450.0)
    return {"ah1z": text, "ah1z_rotor": rotor, "ah1z_tail": tail_file("Bell AH-1Z", main, tail),
            "ah1z_engine": engine_file("Bell AH-1Z", 3600)}


def main():
    files = {}
    for name, s in HELICOPTERS.items():
        files |= aircraft(name, s)
    if len(sys.argv) > 1:
        files |= ah1z(Path(sys.argv[1]))
    for name, text in files.items():
        (OUT / f"{name}.xml").write_text(text)
    print(*files)


main()
