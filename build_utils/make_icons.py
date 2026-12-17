"""Regenerate the derived application icons from the base icon.

Reads `assets/icon/app_icon.png` and writes, alongside it:

* `app_icon.ico`: the Windows executable icon, embedded by `crates/vid2pdf-gui/build.rs`
* `app_icon_256.png`: the runtime window icon, embedded by `crates/vid2pdf-gui/src/main.rs`

The base icon must be a square PNG of at least 256x256 pixels.

Usage, from the repository root:

    python -m pip install -r build_utils/requirements.txt
    python build_utils/make_icons.py
"""

from pathlib import Path

from PIL import Image

ICON_DIR = Path(__file__).resolve().parent.parent / "assets" / "icon"
SOURCE = ICON_DIR / "app_icon.png"
ICO_OUT = ICON_DIR / "app_icon.ico"
WINDOW_ICON_OUT = ICON_DIR / "app_icon_256.png"

# Sizes Windows requests for Explorer, the taskbar and title bars at common display scalings.
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)
WINDOW_ICON_SIZE = 256


def resized(base: Image.Image, size: int) -> Image.Image:
    """Return a copy of `base` scaled to `size` x `size`."""
    return base.resize((size, size), Image.Resampling.LANCZOS)


def main() -> None:
    with Image.open(SOURCE) as src:
        base = src.convert("RGBA")

    width, height = base.size
    if width != height:
        raise SystemExit(f"{SOURCE} must be square, got {width}x{height}")
    if width < max(ICO_SIZES):
        raise SystemExit(f"{SOURCE} must be at least {max(ICO_SIZES)}px, got {width}px")

    frames = [resized(base, size) for size in ICO_SIZES]
    frames[-1].save(
        ICO_OUT,
        format="ICO",
        sizes=[(size, size) for size in ICO_SIZES],
        append_images=frames[:-1],
    )
    resized(base, WINDOW_ICON_SIZE).save(WINDOW_ICON_OUT, format="PNG", optimize=True)

    with Image.open(ICO_OUT) as ico:
        written = sorted(ico.info["sizes"])
    print(f"Wrote {ICO_OUT.name} with sizes {', '.join(f'{w}x{h}' for w, h in written)}")
    print(f"Wrote {WINDOW_ICON_OUT.name} at {WINDOW_ICON_SIZE}x{WINDOW_ICON_SIZE}")


if __name__ == "__main__":
    main()
