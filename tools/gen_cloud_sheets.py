#!/usr/bin/env python3
"""The patterns of the sheet clouds: assets/sky/cloud_sheets.png (src/weather/sheets.rs).

Three RGBA pictures of SIZE x SIZE texels, one over the other, each channel a pattern of its own
that repeats seamlessly (0..255):

  first   R  stratocumulus from above: round heads on heads, as a cauliflower (height)
          G  stratus from above: broad low backs, a few winding furrows (height)
          B  a sheet from below: soft pebbles and rolls (thickness)
          A  the grains of altocumulus, here and there in ripples (thickness)
  second  R  cirrus fibratus: tufts and the filaments the wind combs out of them (thickness)
          G  cirrus uncinus: hooks, a dense head and a tail that bends into the wind (thickness)
          B  a fibrous veil: cirrostratus, altostratus (thickness)
          A  banks: where a sheet is, evenly spread over 0..255 (a threshold gives the cover)
  third   R  the flakes of cirrocumulus, in rows across the wind (thickness); the rest is free

The wind blows towards +x. Needs numpy, scipy and Pillow; run it from the repository's root.
"""

import sys

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.spatial import cKDTree

SIZE = 1024
Y, X = np.mgrid[0:SIZE, 0:SIZE].astype(np.float32)
KY, KX = np.meshgrid(np.fft.fftfreq(SIZE) * SIZE, np.fft.rfftfreq(SIZE) * SIZE, indexing="ij")
K = np.hypot(KX, KY)


def noise(seed, spectrum):
    """Seamless noise with this spectrum (over waves per tile), mean 0, deviation 1."""
    white = np.random.default_rng(seed).standard_normal((SIZE, SIZE))
    f = np.fft.rfft2(white) * spectrum
    f[0, 0] = 0
    n = np.fft.irfft2(f, (SIZE, SIZE))
    return (n / n.std()).astype(np.float32)


def fractal(seed, waves, slope=1.8, finest=400.0):
    """Fractal noise whose largest features come `waves` times to the tile."""
    return noise(seed, np.where(K < waves, (K / waves) ** 2, (np.maximum(K, 1e-3) / waves) ** -slope) * np.exp(-((K / finest) ** 2)))


def band(seed, waves, width, turn=0.0, spread=None):
    """Noise of about one wavelength; with `spread` (radians) its waves run about across `turn`."""
    s = np.exp(-(((K - waves) / width) ** 2))
    if spread is not None:
        a = np.angle(np.exp(2j * (np.arctan2(KY, KX) - turn))) / 2
        s = s * np.exp(-((a / spread) ** 2))
    return noise(seed, s)


def sample(img, x, y):
    return map_coordinates(img, [y, x], order=1, mode="grid-wrap").astype(np.float32)


def ramp(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def level(img, lo=0.5, hi=99.5):
    a, b = np.percentile(img, [lo, hi])
    return np.clip((img - a) / (b - a), 0, 1)


def even(img):
    """The same picture, every value as frequent as any other."""
    rank = np.empty(img.size, np.float32)
    rank[np.argsort(img, axis=None)] = np.linspace(0, 1, img.size, dtype=np.float32)
    return rank.reshape(img.shape)


def points(seed, count, crowd=None):
    """Scattered points, not too close to each other, closer where `crowd` (0..1) is high."""
    rng = np.random.default_rng(seed)
    p = rng.random((count * 4, 2)) * SIZE
    want = np.ones(len(p)) if crowd is None else crowd[p[:, 1].astype(int) % SIZE, p[:, 0].astype(int) % SIZE]
    p = p[rng.random(len(p)) < 0.08 + 0.92 * want]
    gap = 0.62 * SIZE / np.sqrt(count)
    own = gap if crowd is None else gap * (1.45 - 0.9 * want_at(crowd, p))
    keep = np.ones(len(p), bool)
    for i, near in enumerate(cKDTree(p, boxsize=SIZE).query_ball_point(p, own)):
        if keep[i]:
            keep[[j for j in near if j > i]] = False
    return p[keep]


def want_at(img, p):
    return img[p[:, 1].astype(int) % SIZE, p[:, 0].astype(int) % SIZE]


def cells(p, x, y):
    """Where (x, y) is in the cell round the nearest point: 0 in its middle, 1 on its border;
    and the cell's number."""
    d, i = cKDTree(p, boxsize=SIZE).query(np.stack([x % SIZE, y % SIZE], -1), k=2, workers=-1)
    return (2 * d[..., 0] / (d[..., 0] + d[..., 1] + 1e-6)).astype(np.float32), i[..., 0]


def soft(img, k=1.0):
    """`level` without its cut tops and bottoms."""
    return 0.5 + 0.5 * np.tanh(k * (img - img.mean()) / (2 * img.std())).astype(np.float32)


def heads(p, x, y, seed, least):
    """Round heads side by side, each of its own height (`least`..1)."""
    c, who = cells(p, x, y)
    return (least + (1 - least) * np.random.default_rng(seed).random(who.max() + 1)[who]) * (1 - c * c), c


def ball(h, x, y, z, r, flat=1.0):
    """Raises the height `h` to a ball round (x, y, z)."""
    n = int(np.ceil(r))
    cx, cy = int(np.floor(x)), int(np.floor(y))
    i, j = np.arange(cy - n, cy + n + 2), np.arange(cx - n, cx + n + 2)
    d = r * r - ((j - x) ** 2)[None, :] - ((i - y) ** 2)[:, None]
    at = np.ix_(i % SIZE, j % SIZE)
    h[at] = np.maximum(h[at], np.where(d > 0, z + flat * np.sqrt(np.maximum(d, 0)), -1e3))


def stratocumulus():
    """Heads on heads on heads, as a cauliflower."""
    rng = np.random.default_rng(1)
    crowd = ramp(fractal(2, 3, 2.5), -1.2, 1.2)
    p = points(4, 230, crowd)
    room = cKDTree(p, boxsize=SIZE).query(p, k=4)[0][:, 1:].mean(1) * 0.5
    # Between the heads: a lower, softer sheet.
    h = -9 + 5 * fractal(6, 14, 1.9)
    for x, y in points(7, 5000):
        ball(h, x, y, -11 + 6 * rng.random(), rng.uniform(5, 11), 0.8)
    for (x, y), r in zip(p, room):
        r *= rng.uniform(1.15, 1.5)
        top = 0.5 * r
        for _ in range(34):
            # A child on the big head: its place, the height of the head there, its size.
            q, a = np.sqrt(rng.random()) * 0.92, rng.random() * 2 * np.pi
            u, v = x + r * q * np.cos(a), y + 0.9 * r * q * np.sin(a)
            w = top * np.sqrt(1 - q * q)
            c = r * rng.uniform(0.2, 0.42) * (1 - 0.35 * q)
            ball(h, u, v, w - 0.3 * c, c, 0.85)
            for _ in range(9):
                e, b = np.sqrt(rng.random()) * 0.95, rng.random() * 2 * np.pi
                f = c * rng.uniform(0.2, 0.42)
                ball(h, u + c * e * np.cos(b), v + c * e * np.sin(b), w - 0.3 * c + 0.85 * c * np.sqrt(1 - e * e) - 0.35 * f, f)
    return level(gaussian_filter(h, 0.8, mode="wrap"), 0.5, 99.95)


def stratus():
    x, y = X + 9 * fractal(21, 3, 3.0), Y + 9 * fractal(22, 3, 3.0)
    backs = sample(noise(23, np.exp(-(((K - 7) / 4) ** 2))), x, y)
    small = sample(noise(24, np.exp(-(((K - 22) / 9) ** 2))), x, y)
    winding = sample(noise(25, np.exp(-(((K - 6) / 3) ** 2)) * np.exp(-((KX / 5) ** 2))), x, y)
    furrow = np.exp(-((winding / 0.14) ** 2)) * ramp(fractal(26, 4, 2.0), -0.2, 1.2)
    wisps = fractal(27, 40, 1.8)
    return soft(0.6 * backs + 0.22 * small + 0.035 * wisps - 0.6 * gaussian_filter(furrow, 4.0, mode="wrap"))


def underside():
    x, y = X + 9 * fractal(31, 4, 2.2), Y + 9 * fractal(32, 4, 2.2)
    pebbles = sample(band(33, 13, 5), x, y)
    rolls = sample(band(34, 11, 3.5, 0.15, 0.4), x, y)
    where = ramp(fractal(35, 2.5, 2.5), -0.7, 0.7)
    return soft(pebbles + (rolls - pebbles) * where + 0.25 * fractal(36, 24, 1.9))


def grains():
    x, y = X + 9 * fractal(41, 4, 2.2), Y + 9 * fractal(42, 4, 2.2)
    x, y = x + 1.3 * fractal(43, 60, 1.8), y + 1.3 * fractal(44, 60, 1.8)
    puffs, _ = heads(points(45, 2600), x, y, 46, 0.5)
    ripples = np.clip(0.5 + 0.3 * sample(band(47, 42, 7, 0.0, 0.3), x, y), 0, 1)
    where = 0.8 * ramp(fractal(48, 3, 2.5), 0.0, 1.0)
    g = puffs + (ripples * (0.5 + 0.7 * puffs) - puffs) * where
    # Round holes in a thin sheet, where the grains have joined.
    holes = ramp(fractal(40, 3, 2.5), 0.7, 1.5)
    g = g + (0.75 - 0.75 * puffs - g) * holes
    return level(gaussian_filter(g, 1.0, mode="wrap") + 0.025 * fractal(49, 60, 1.6), 0.5, 99.8)


def rows(seed, count, along):
    """Points in rows across the wind, `count` rows of about `along` points."""
    rng = np.random.default_rng(seed); gap = SIZE / count; p = []
    for i in range(count):
        n = along + rng.integers(-2, 3)
        y = (np.arange(n) + rng.random() + 0.2 * rng.standard_normal(n)) * SIZE / n
        x = (i + 0.5) * gap + 0.13 * gap * rng.standard_normal(n)
        keep = rng.random(n) < 0.93
        p.append(np.stack([x, y], -1)[keep])
    return np.concatenate(p) % SIZE


def flakes():
    """Soft round flakes in rows across the wind, running into one another."""
    # Bent by a smooth swell only: the rows keep the same way all over.
    swell = np.exp(-((K / 2.2) ** 2))
    x, y = X + 17 * noise(41, swell), Y + 12 * noise(42, swell)
    x, y = x + 2.2 * fractal(43, 24, 2.2), y + 2.2 * fractal(44, 24, 2.2)
    p = rows(45, 40, 40)
    d, i = cKDTree(p, boxsize=SIZE).query(np.stack([x % SIZE, y % SIZE], -1), k=4, workers=-1)
    own = np.random.default_rng(46).random(len(p) + 1)
    r = 18.0 * (0.6 + 0.6 * own)
    g = np.zeros((SIZE, SIZE), np.float32)
    for k in range(4):
        t = np.clip(1 - (d[..., k] / r[i[..., k]]) ** 2, 0, 1)
        # (Not cells with cracks between them.)
        g = g + (0.5 + 0.5 * own[i[..., k]]) * t * t * (1 - 0.4 * g)
    # The rows show, here more, there less.
    row = np.cos(2 * np.pi * (x * 40 / SIZE - 0.5))
    g = g * (1 + (0.18 * ramp(fractal(50, 3, 2.4), -0.9, 0.9)) * row)
    waves = ramp(sample(band(47, 7, 2.0, 0.0, 0.22), x, y), -1.9, 0.9)
    patches = ramp(fractal(48, 4, 1.9), -1.7, 0.7)
    much = (0.35 + 0.65 * waves) * (0.35 + 0.65 * patches)
    g = g * much * (1 + 0.13 * fractal(49, 30, 2.0)) + 0.24 * much
    return level(gaussian_filter(np.maximum(g, 0), 1.6, mode="wrap"), 0.5, 99.85)


def stream(source, turn, length, steps, hook=0.0, bend=1.0):
    """What the wind draws out of `source`: each texel leaves a trail downwind that thins out over
    `length` texels, turned by `turn` (radians) and, with `hook`, first falling across the wind."""
    out = np.zeros_like(source)
    x, y, total = X.copy(), Y.copy(), 0.0
    step = 3.2 * length / steps
    for i in range(steps):
        s = i * step
        w = np.exp(-s / length) * (1 - (i / steps) ** 2)
        out += w * sample(source, x, y)
        total += w
        a = sample(turn, x, y)
        # Back towards the head: near it the trail runs across the wind.
        across = hook * np.exp(-s / bend)
        x -= step * (np.cos(a) - across * np.sin(a))
        y -= step * (np.sin(a) + across * np.cos(a))
    return out / total


def fibratus():
    turn = 0.38 * fractal(51, 2.0, 2.8)
    clumps = ramp(fractal(52, 5, 1.7), 0.1, 1.9)
    fine = ramp(noise(53, np.exp(-(((K - 150) / 110) ** 2))), 0.5, 2.6)
    tufts = clumps * (0.12 + fine)
    long = stream(tufts, turn, 95, 110, 0.9, 26)
    short = stream(tufts * ramp(fractal(54, 9, 1.8), -0.3, 1.2), turn, 26, 40, 0.6, 10)
    return level(np.sqrt(level(long, 2, 99.8)) + 0.75 * level(short, 5, 99.8), 1, 99.8)


def uncinus():
    turn = 0.22 * fractal(61, 2.0, 2.8)
    # The heads: small arcs across the wind, in loose flocks.
    rng = np.random.default_rng(62)
    head = np.zeros((SIZE, SIZE), np.float32)
    flock = ramp(fractal(63, 3, 2.2), -0.2, 1.2)
    p = points(64, 150, flock)
    p = p[rng.random(len(p)) < 0.15 + 0.85 * want_at(flock, p)]
    for px, py in p:
        size = rng.uniform(4, 15) * (0.6 + 0.8 * rng.random())
        dx = (X - px + SIZE / 2) % SIZE - SIZE / 2
        dy = (Y - py + SIZE / 2) % SIZE - SIZE / 2
        dx += dy * dy / (3.2 * size)
        blob = np.exp(-((dx / (0.36 * size)) ** 2) - (dy / size) ** 2)
        head += rng.uniform(0.5, 1.0) * blob
    strands = 0.25 + ramp(sample(noise(65, np.exp(-(((K - 120) / 80) ** 2))), X, Y), -0.6, 1.8)
    tail = stream(head * strands, turn, 75, 100, 1.5, 24)
    near = stream(head * strands, turn, 16, 30, 1.2, 14)
    return level(1.3 * level(tail, 5, 99.7) ** 0.7 + 0.8 * level(near, 5, 99.9) ** 0.8, 5, 99.9)


def veil():
    turn = 0.2 * fractal(71, 1.6, 3.0)
    threads = ramp(noise(72, np.exp(-(((K - 70) / 80) ** 2))), -1.0, 2.6)
    fibres = stream(threads, turn, 80, 60)
    broad = stream(ramp(fractal(73, 4, 2.0), -1.5, 1.8), turn, 60, 40)
    return level(0.7 * level(broad) + 0.3 * level(fibres), 0.5, 99.5)


def banks():
    turn = 0.45 * fractal(81, 2.0, 3.0)
    lumps = fractal(82, 3.2, 1.6)
    return even(0.55 * (lumps / lumps.std()) + 1.0 * (lambda d: (d - d.mean()) / d.std())(stream(lumps, turn, 40, 40)))


PATTERNS = [stratocumulus, stratus, underside, grains, fibratus, uncinus, veil, banks, flakes]


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/sky/cloud_sheets.png"
    from concurrent.futures import ProcessPoolExecutor

    with ProcessPoolExecutor(4) as pool:
        maps = list(pool.map(make, range(len(PATTERNS))))
    # (A little random rounding: no steps on the smooth slopes.)
    dither = np.random.default_rng(99).random((SIZE, SIZE))
    texels = [np.clip(np.floor(m * 254 + dither), 0, 255).astype(np.uint8) for m in maps]
    texels += [np.zeros((SIZE, SIZE), np.uint8)] * (-len(texels) % 4)
    sheet = np.concatenate([np.stack(texels[i : i + 4], -1) for i in range(0, len(texels), 4)])
    Image.fromarray(sheet, "RGBA").save(out, optimize=True)


def make(i):
    return PATTERNS[i]()


if __name__ == "__main__":
    main()
