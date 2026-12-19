"""Join light and dark screenshots of the same size into one image split along the diagonal."""

from pathlib import Path

from PIL import Image, ImageDraw

SUPERSAMPLE = 4


def main(light_path: Path, dark_path: Path, out_path: Path) -> None:
    """Write `out_path` with `light_path` in the upper-left triangle and `dark_path` below it."""
    light = Image.open(light_path).convert("RGB")
    dark = Image.open(dark_path).convert("RGB")
    if light.size != dark.size:
        raise SystemExit(f"Screenshot sizes differ: {light.size} vs. {dark.size}")
    w, h = light.size

    # Mask is white where the light image shows: the upper-left triangle.
    big = Image.new("L", (w * SUPERSAMPLE, h * SUPERSAMPLE), 0)
    ImageDraw.Draw(big).polygon([(0, 0), (w * SUPERSAMPLE, 0), (0, h * SUPERSAMPLE)], fill=255)
    mask = big.resize((w, h), Image.Resampling.LANCZOS)

    Image.composite(light, dark, mask).save(out_path, optimize=True)
    print(out_path, w, h)
