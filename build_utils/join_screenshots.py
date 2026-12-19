from pathlib import Path

from PIL import Image, ImageDraw

SUPERSAMPLE = 4


def main(light_path: Path, dark_path: Path, out_path: Path) -> None:
    """
    Join the provided light and dark screenshots along the diagonal and write to `out_path`.

    The light screenshot is shown in the upper-left triangle, and the dark screenshot is shown in
    the lower-right triangle.

    NOTE: `light_path` and `dark_path` must be the same size, otherwise the helper will raise.
    """
    light = Image.open(light_path).convert("RGB")
    dark = Image.open(dark_path).convert("RGB")

    if light.size != dark.size:
        raise SystemExit(f"Screenshot sizes differ: {light.size} vs. {dark.size}")
    w, h = light.size

    big = Image.new("L", (w * SUPERSAMPLE, h * SUPERSAMPLE), 0)
    ImageDraw.Draw(big).polygon([(0, 0), (w * SUPERSAMPLE, 0), (0, h * SUPERSAMPLE)], fill=255)
    mask = big.resize((w, h), Image.Resampling.LANCZOS)

    Image.composite(light, dark, mask).save(out_path, optimize=True)
    print(out_path, w, h)
