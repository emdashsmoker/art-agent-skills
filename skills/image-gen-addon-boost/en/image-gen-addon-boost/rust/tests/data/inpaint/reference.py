"""Creates the reference files for the test that composites a redrawn part.

It calls the functions of region_fix.py of the original skill (image-gen) as they are and saves the mask, the paste mask and the composites.
Usage: python reference.py <scripts folder of the image-gen skill> <source photo> <this folder>
"""
import sys
from pathlib import Path

from PIL import Image, ImageOps

sys.path.insert(0, sys.argv[1])
import region_fix  # noqa: E402

BOX = [70, 60, 130, 100]
DRAWN_SIZE = 64
out = Path(sys.argv[3])
image = Image.open(sys.argv[2]).convert("RGB").resize((200, 160), Image.LANCZOS)
image.save(out / "image.png")
crop = region_fix.square_crop_box(BOX, *image.size)
area, mask, side = image.crop(crop), region_fix.build_mask(BOX, crop), crop[2] - crop[0]
mask.save(out / "mask.png")
region_fix.build_fade(BOX, crop).save(out / "fade.png")

# Basic method: in place of a picture drawn by the model, lays the area with inverted colors over the original
painted = ImageOps.invert(area.resize((region_fix.CROP_SIZE,) * 2, Image.LANCZOS))
painted = region_fix.enlarge(painted, side, False, "cpu")
region_fix.paste_back(image, painted, crop, mask).crop(crop).save(out / "basic.png")

# Precise method: lays over a picture with the colors of the whole area shifted and a solid rectangle drawn inside the box
drawn = area.resize((DRAWN_SIZE,) * 2, Image.LANCZOS).point(lambda v: v * 9 // 10 + 20)
drawn.paste((30, 200, 90), (28, 26, 40, 36))
drawn = region_fix.enlarge(drawn, side, False, "cpu")
drawn = region_fix.match_colors(drawn, area, mask)
region_fix.paste_back(image, drawn, crop, region_fix.build_fade(BOX, crop)).crop(crop).save(out / "precise.png")
print(crop)
