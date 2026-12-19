import sys

from PIL import Image, ImageDraw

SUPERSAMPLE = 4

light_path, dark_path, out_path = sys.argv[1:4]
light = Image.open(light_path).convert("RGB")
dark = Image.open(dark_path).convert("RGB")
assert light.size == dark.size, (light.size, dark.size)
w, h = light.size

# Mask is white where the light image shows: the upper-left triangle.
big = Image.new("L", (w * SUPERSAMPLE, h * SUPERSAMPLE), 0)
ImageDraw.Draw(big).polygon([(0, 0), (w * SUPERSAMPLE, 0), (0, h * SUPERSAMPLE)], fill=255)
mask = big.resize((w, h), Image.Resampling.LANCZOS)

Image.composite(light, dark, mask).save(out_path, optimize=True)
print(out_path, w, h)
