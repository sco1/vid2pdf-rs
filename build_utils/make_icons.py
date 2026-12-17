"""Regenerate the derived application icons from the base icon.

Reads `assets/icon/app_icon.png` and writes, alongside it:

* `app_icon.ico`: the Windows executable icon, embedded by `crates/vid2pdf-gui/build.rs`
* `app_icon.icns`: the macOS application bundle icon
* `app_icon_256.png`: the runtime window icon, embedded by `crates/vid2pdf-gui/src/main.rs`

The base icon must be a square PNG of at least 1024x1024 pixels, the largest macOS icon size.

Usage, from the repository root:

    python -m pip install -r build_utils/requirements.txt
    python build_utils/make_icons.py
"""

from pathlib import Path

from PIL import Image

ICON_DIR = Path(__file__).resolve().parent.parent / "assets" / "icon"
SOURCE = ICON_DIR / "app_icon.png"
ICO_OUT = ICON_DIR / "app_icon.ico"
ICNS_OUT = ICON_DIR / "app_icon.icns"
WINDOW_ICON_OUT = ICON_DIR / "app_icon_256.png"

# Sizes Windows requests for Explorer, the taskbar and title bars at common display scalings.
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)
# Pixel sizes of the entries Pillow writes to an ICNS file: 16 to 512 points at 1x and 2x.
ICNS_SIZES = (32, 64, 128, 256, 512, 1024)
WINDOW_ICON_SIZE = 256
MIN_SOURCE_SIZE = max(ICNS_SIZES)


def resized(base: Image.Image, size: int) -> Image.Image:
    """Return a copy of `base` scaled to `size` x `size`."""
    return base.resize((size, size), Image.Resampling.LANCZOS)


def format_sizes(sizes: list[tuple[int, int]]) -> str:
    """Format pixel sizes as a comma-separated `WxH` list."""
    return ", ".join(f"{w}x{h}" for w, h in sizes)


def main() -> None:
    with Image.open(SOURCE) as src:
        base = src.convert("RGBA")

    width, height = base.size
    if width != height:
        raise SystemExit(f"{SOURCE} must be square, got {width}x{height}")
    if width < MIN_SOURCE_SIZE:
        raise SystemExit(f"{SOURCE} must be at least {MIN_SOURCE_SIZE}px, got {width}px")

    frames = [resized(base, size) for size in ICO_SIZES]
    frames[-1].save(
        ICO_OUT,
        format="ICO",
        sizes=[(size, size) for size in ICO_SIZES],
        append_images=frames[:-1],
    )

    # Pillow uses a provided image for each entry of the same width, resizing only if none matches
    frames = [resized(base, size) for size in ICNS_SIZES]
    frames[-1].save(ICNS_OUT, format="ICNS", append_images=frames[:-1])

    resized(base, WINDOW_ICON_SIZE).save(WINDOW_ICON_OUT, format="PNG", optimize=True)
    print(f"Wrote {WINDOW_ICON_OUT.name} at {WINDOW_ICON_SIZE}x{WINDOW_ICON_SIZE}")

    with Image.open(ICO_OUT) as ico:
        written = sorted(ico.info["sizes"])
    print(f"Wrote {ICO_OUT.name} with sizes {format_sizes(written)}")

    with Image.open(ICNS_OUT) as icns:
        written = sorted({(w * scale, h * scale) for w, h, scale in icns.info["sizes"]})
    print(f"Wrote {ICNS_OUT.name} with sizes {format_sizes(written)}")


if __name__ == "__main__":
    main()
