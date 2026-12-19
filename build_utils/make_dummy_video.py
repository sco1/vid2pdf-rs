import math
import random
import subprocess
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

W, H = 1280, 720
FPS = 30
SECONDS = 15
SS = 2  # supersampling factor for the parachute layer

SKY_TOP = (62, 118, 186)
SKY_BOTTOM = (176, 208, 236)

# The camera falls with the jumper; world y is measured in pixels, increasing downward
FALL_SPEED = 26.0  # px/s of world scroll
GROUND_Y = H + FALL_SPEED * SECONDS - 300  # ground line in world space, visible near the end

rng = random.Random(7)


def sky() -> Image.Image:  # noqa: D103
    # A vertical gradient from `SKY_TOP` to `SKY_BOTTOM`
    img = Image.new("RGB", (W, H))
    d = ImageDraw.Draw(img)
    for y in range(H):
        t = y / (H - 1)
        c = tuple(round(a + (b - a) * t) for a, b in zip(SKY_TOP, SKY_BOTTOM, strict=True))
        d.line([(0, y), (W, y)], fill=c)

    return img


def cloud_sprite(w: int, h: int) -> Image.Image:  # noqa: D103
    # A fluffy cloud: overlapping white puffs, softened
    pad = 40
    img = Image.new("RGBA", (w + 2 * pad, h + 2 * pad), (255, 255, 255, 0))
    d = ImageDraw.Draw(img)
    for _ in range(14):
        r = rng.uniform(0.22, 0.42) * h
        cx = pad + rng.uniform(r, w - r)
        cy = pad + h * 0.62 - rng.uniform(0, h * 0.35)
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(255, 255, 255, 215))

    # A row of smaller puffs along the bottom, so the outline stays round
    n = 6
    for i in range(n):
        r = h * rng.uniform(0.18, 0.24)
        cx = pad + w * (0.12 + 0.76 * i / (n - 1))
        cy = pad + h * 0.72
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(255, 255, 255, 215))

    return img.filter(ImageFilter.GaussianBlur(7))


def make_clouds():  # noqa: D103
    # Clouds scattered over the descent, each with its own drift and parallax depth
    clouds = []
    world_span = H + FALL_SPEED * SECONDS
    for _ in range(16):
        w = rng.randint(180, 380)
        h = int(w * rng.uniform(0.38, 0.55))
        clouds.append(
            {
                "sprite": cloud_sprite(w, h),
                "x": rng.uniform(-150, W - 50),
                "y": rng.uniform(-100, world_span - 380),  # keep clear of the ground
                "drift": rng.uniform(4, 12),  # wind, px/s
                "depth": rng.uniform(0.6, 1.3),  # parallax
            }
        )

    return clouds


def ground_layer() -> Image.Image:  # noqa: D103
    # Rolling field with a band of round trees, drawn once
    gh = 420
    img = Image.new("RGBA", (W, gh), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    # Distant tree line
    x = -20
    while x < W + 40:
        r = rng.randint(14, 26)
        d.ellipse([x - r, 40 - r + rng.randint(-6, 6), x + r, 40 + r], fill=(86, 128, 72, 255))
        x += rng.randint(16, 28)
    d.rectangle([0, 40, W, gh], fill=(108, 152, 82, 255))

    # Field bands
    for i, c in enumerate([(122, 168, 92), (114, 160, 86), (128, 174, 98)]):
        y0 = 70 + i * 70
        d.rectangle([0, y0, W, y0 + 70], fill=c + (255,))

    return img


def parachute_layer(sway_deg: float) -> Image.Image:  # noqa: D103
    # Canopy, lines and jumper, pivoting about the canopy
    s = SS
    lw, lh = 360 * s, 300 * s
    img = Image.new("RGBA", (lw, lh), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    cx = lw / 2
    top, rim = 10 * s, 104 * s  # canopy top and rim height
    half = 150 * s
    box = [cx - half, top, cx + half, top + 2 * (rim - top)]

    # Striped canopy: alternating wedges of the upper half-ellipse
    colors = [(222, 62, 52), (250, 246, 236), (244, 160, 46), (250, 246, 236)]
    n = 12
    for i in range(n):
        a0 = 180 + i * 180 / n
        d.pieslice(box, a0, a0 + 180 / n, fill=colors[i % len(colors)])

    # Scalloped rim
    cells = 12
    for i in range(cells):
        x0 = cx - half + i * (2 * half / cells)
        x1 = x0 + 2 * half / cells
        d.chord([x0, rim - 9 * s, x1, rim + 9 * s], 0, 180, fill=colors[i % len(colors)])

    # Suspension lines to the jumper's hands
    hands = (cx, 200 * s)
    for i in range(cells + 1):
        x = cx - half + i * (2 * half / cells)
        d.line([(x, rim), hands], fill=(70, 70, 80), width=max(1, s))

    # Jumper
    body_top = 214 * s
    d.line(
        [(cx - 10 * s, body_top + 4 * s), (hands[0] - 14 * s, hands[1] - 2 * s)],
        fill=(38, 92, 168),
        width=6 * s,
    )
    d.line(
        [(cx + 10 * s, body_top + 4 * s), (hands[0] + 14 * s, hands[1] - 2 * s)],
        fill=(38, 92, 168),
        width=6 * s,
    )
    d.ellipse([cx - 9 * s, body_top - 20 * s, cx + 9 * s, body_top - 2 * s], fill=(40, 40, 48))
    d.rounded_rectangle(
        [cx - 12 * s, body_top, cx + 12 * s, body_top + 40 * s],
        radius=6 * s,
        fill=(38, 92, 168),
    )
    d.line(
        [(cx - 6 * s, body_top + 38 * s), (cx - 9 * s, body_top + 70 * s)],
        fill=(54, 54, 62),
        width=7 * s,
    )
    d.line(
        [(cx + 6 * s, body_top + 38 * s), (cx + 9 * s, body_top + 70 * s)],
        fill=(54, 54, 62),
        width=7 * s,
    )

    img = img.rotate(sway_deg, resample=Image.Resampling.BICUBIC, center=(cx, rim))
    return img.resize((lw // s, lh // s), Image.Resampling.LANCZOS)


def main(out: Path) -> int:
    """Call ffmpeg to generate a parachute mock video & to `out`, returning ffmpeg's exit code."""
    base_sky = sky()
    clouds = make_clouds()
    ground = ground_layer()

    ffmpeg = subprocess.Popen(
        [
            "ffmpeg",
            "-y",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-s",
            f"{W}x{H}",
            "-r",
            str(FPS),
            "-i",
            "-",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-crf",
            "20",
            "-movflags",
            "+faststart",
            out,
        ],
        stdin=subprocess.PIPE,
    )
    assert ffmpeg.stdin is not None  # Set by stdin=PIPE

    for f in range(FPS * SECONDS):
        t = f / FPS
        cam = FALL_SPEED * t  # world y at the top of the frame
        frame = base_sky.copy()

        for c in sorted(clouds, key=lambda c: c["depth"]):
            x = (c["x"] + c["drift"] * t) % (W + 400) - 200
            y = c["y"] - cam * c["depth"]
            frame.paste(c["sprite"], (round(x), round(y)), c["sprite"])

        gy = GROUND_Y - cam
        if gy < H:
            frame.paste(ground, (0, round(gy)), ground)

        sway = 5.0 * math.sin(2 * math.pi * t / 3.6)
        chute = parachute_layer(sway)
        px = W / 2 - chute.width / 2 + 18 * math.sin(2 * math.pi * t / 7.0)
        py = 150 + 6 * math.sin(2 * math.pi * t / 2.3)
        frame.paste(chute, (round(px), round(py)), chute)

        ffmpeg.stdin.write(frame.tobytes())
    ffmpeg.stdin.close()

    return ffmpeg.wait()
