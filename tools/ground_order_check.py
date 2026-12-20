#!/usr/bin/env python3
"""Checks that the ground surfaces are drawn in their layer order, and that they do not flicker.

The palette vertex shader (assets/shaders/palette.wgsl) turns a surface's key (scenery/projection.rs)
into a depth bias. Coplanar surfaces seen at a grazing angle, like a runway's asphalt, tyre marks
and paint, are only a few keys apart, so a bias that is too small lets the rasterizer's depth error
swap them: lines cut by the asphalt, flickering as the camera moves.

The check flies a free camera along a runway, a few centimetres at a time, with the real shader and
with a reference copy of it whose steps are huge (the order is then perfect, as long as nothing else
is wrong). For each position it counts the pixels that differ from the reference, and, along the
sequence, the pixels that change from one image to the next beyond what the neighbouring images
predict (the second difference). It fails when the median gap or the flicker is too large.

    python tools/ground_order_check.py [--exe PATH] [--theater ID] [--pos X,Z] [--yaw DEG]

Needs a built game (debug or release), a GPU, python3 with numpy and Pillow. The reference tree is
made in target/ground-order-check (the shaders copied, the rest of assets/ linked). About 15 s per
image, two images per position. Reference tree and images stay there to be looked at.
"""

import argparse
import math
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "ground-order-check"
# The reference's relative depth bias of one key: far larger than the depth buffer's error.
HUGE_STEP = "0.00005"
STEP_CONSTS = ("PRIORITY_STEP", "PRIORITY_STEP_HI")


def default_exe():
    """The most recently built game, release or debug."""
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    name = "stealth-mission-89" + (".exe" if os.name == "nt" else "")
    found = [target / p / name for p in ("release", "debug") if (target / p / name).exists()]
    return max(found, key=lambda e: e.stat().st_mtime) if found else target / "debug" / name


def link(src: Path, dst: Path):
    """A directory link (a junction on Windows, which needs no privilege)."""
    if dst.exists():
        return
    if os.name == "nt":
        subprocess.run(["cmd", "/c", "mklink", "/J", str(dst), str(src)], check=True, stdout=subprocess.DEVNULL)
    else:
        os.symlink(src, dst, target_is_directory=True)


def make_tree(tree: Path, shader_text: str):
    """`tree/assets`: the real assets, except `shaders/`, which is a copy holding `shader_text`."""
    assets = tree / "assets"
    assets.mkdir(parents=True, exist_ok=True)
    for entry in (ROOT / "assets").iterdir():
        if entry.name == "shaders":
            continue
        dst = assets / entry.name
        if entry.is_dir():
            link(entry, dst)
        elif not dst.exists():
            shutil.copy2(entry, dst)
    shaders = assets / "shaders"
    shaders.mkdir(exist_ok=True)
    for entry in (ROOT / "assets" / "shaders").iterdir():
        if entry.is_file() and entry.name != "palette.wgsl":
            shutil.copy2(entry, shaders / entry.name)
    (shaders / "palette.wgsl").write_text(shader_text, encoding="utf-8", newline="\n")


def huge_steps(shader: str) -> str:
    for name in STEP_CONSTS:
        shader, n = re.subn(rf"(const {name}: f32 = )[0-9.eE+-]+;", rf"\g<1>{HUGE_STEP};", shader)
        if n != 1:
            sys.exit(f"palette.wgsl has no `const {name}: f32`: update this tool with the shader.")
    return shader


def shoot(exe: Path, tree: Path, png: Path, args: list, tries=3):
    env = dict(os.environ, BEVY_ASSET_ROOT=str(tree), SM89_HOME=str(WORK / "home"))
    env.pop("SM89_PROFILE", None)
    if os.name == "nt":
        # A debug build links Bevy and std dynamically.
        dirs = [str(exe.parent / "deps")]
        try:
            sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True).stdout.strip()
            dirs.append(str(Path(sysroot) / "lib" / "rustlib" / "x86_64-pc-windows-msvc" / "lib"))
        except OSError:
            pass
        env["PATH"] = os.pathsep.join(dirs + [env.get("PATH", "")])
    png.parent.mkdir(parents=True, exist_ok=True)
    png.unlink(missing_ok=True)
    for _ in range(tries):
        subprocess.run([str(exe), *args, "--screenshot", str(png)], cwd=tree, env=env, timeout=300,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if png.exists():
            return
    sys.exit(f"the game made no screenshot: {png}")


def load(png: Path):
    return np.asarray(Image.open(png).convert("RGB")).astype(int)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--exe", type=Path, default=default_exe())
    ap.add_argument("--theater", default="central_europe")
    ap.add_argument("--pos", default="343000,-38200", help="Bevy x,z of the first position (on a runway)")
    ap.add_argument("--yaw", default="0", help="degrees; 0 looks along -z")
    ap.add_argument("--alt", default="2.6")
    ap.add_argument("--count", type=int, default=8, help="positions")
    ap.add_argument("--step", type=float, default=0.25, help="metres between positions, along the view")
    ap.add_argument("--frames", type=int, default=600, help="frames to wait before each screenshot")
    ap.add_argument("--max-gap", type=float, default=0.1, help="largest median gap to the reference (percent of pixels)")
    ap.add_argument("--max-flicker", type=float, default=2.0, help="largest flicker, times the reference's (+ 0.03 %% of pixels)")
    ap.add_argument("--reuse", action="store_true", help="measure the images already in target/ground-order-check")
    a = ap.parse_args()

    if not a.reuse and not a.exe.exists():
        sys.exit(f"no game at {a.exe}: build it (cargo build) or give --exe")
    real = (ROOT / "assets" / "shaders" / "palette.wgsl").read_text(encoding="utf-8")
    if not a.reuse:
        make_tree(WORK / "real", real)
        make_tree(WORK / "ref", huge_steps(real))
        x, z = (float(v) for v in a.pos.split(","))
        for i in range(a.count):
            # Straight along the view (yaw 0 looks along -z; other yaws move along that direction).
            dx, dz = math.sin(math.radians(float(a.yaw))), -math.cos(math.radians(float(a.yaw)))
            args = ["--theater", a.theater, "--mission", "1", "--start-hour", "12", "--weather", "clear",
                    "--no-loading-screen", "--window-size", "1280x720", "--freecam",
                    "--shot-frames", str(a.frames),
                    "--pos", f"{x + dx * a.step * i:.3f},{z + dz * a.step * i:.3f}",
                    "--alt", a.alt, "--yaw", a.yaw, "--look-pitch", "-2"]
            for name in ("real", "ref"):
                print(f"position {i + 1}/{a.count} ({name})", flush=True)
                shoot(a.exe, WORK / name, WORK / "shots" / name / f"p{i:02d}.png", args)

    real_imgs = [load(p) for p in sorted((WORK / "shots" / "real").glob("p*.png"))]
    ref_imgs = [load(p) for p in sorted((WORK / "shots" / "ref").glob("p*.png"))]
    if len(real_imgs) != len(ref_imgs) or len(real_imgs) < 3:
        sys.exit("need at least 3 matching positions")
    h = real_imgs[0].shape[0]
    top = int(h * 0.35)  # the sky has no ground surface
    total = real_imgs[0][top:].shape[0] * real_imgs[0].shape[1]

    def gap(a_, b_):
        return int((np.abs(a_[top:] - b_[top:]).sum(axis=2) > 30).sum())

    def flicker(seq):
        out = []
        for i in range(1, len(seq) - 1):
            d = np.abs(seq[i][top:] - (seq[i - 1][top:] + seq[i + 1][top:]) / 2).sum(axis=2)
            out.append(int((d > 40).sum()))
        return out

    gaps = [gap(r, t) for r, t in zip(real_imgs, ref_imgs)]
    fl_real, fl_ref = flicker(real_imgs), flicker(ref_imgs)
    # A screenshot taken while the scenery still loads is far off whatever the order: the median
    # ignores such an outlier.
    med_gap = float(np.median(gaps)) / total * 100
    med_fl, med_fl_ref = float(np.median(fl_real)), float(np.median(fl_ref))
    print()
    print("gap to the reference, pixels per position:", gaps)
    print(f"median gap      {med_gap:.3f} %   (largest allowed {a.max_gap} %)")
    print(f"median flicker  {med_fl:.0f} px   (reference {med_fl_ref:.0f}, largest allowed "
          f"{a.max_flicker} x + {0.0003 * total:.0f})")
    ok = med_gap <= a.max_gap and med_fl <= a.max_flicker * med_fl_ref + 0.0003 * total
    print("OK" if ok else "FAILED: ground surfaces are drawn out of order or flicker")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
