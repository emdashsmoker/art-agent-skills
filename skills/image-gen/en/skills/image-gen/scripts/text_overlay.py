r"""Replace the lettering of a generated image with text drawn by code.

WHY: a model often repeats the same misspelling, while drawn text is always spelled as requested.
     Replacing every text of an image at once keeps one typeface, weight and size per role.
     A box without letters, which a model leaves when it was asked for an empty area, gets the text as well.
HOW: needs Pillow and NumPy only. Without --font, the pinned Pretendard Bold (SIL Open Font License 1.1) is downloaded once
     and checked by SHA-256.

Every text of an image, from the layout that the prompt was written with:
    python text_overlay.py in.png out.png --layout layout.json
One text, in the font of the user, \n starts a new line:
    python text_overlay.py in.png out.png --box 412,153,556,277 --text "시험" --font brand.otf
Erase only, so a model can write the text again on a clean surface:
    python text_overlay.py in.png out.png --box 412,153,556,277
"""
import argparse
import hashlib
import json
import sys
import urllib.request
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, ImageColor, ImageDraw, ImageFont

from common import (CACHE_ROOT, EXIT_INTEGRITY_FAILURE, EXIT_NETWORK_FAILURE, EXIT_OK, EXIT_QUERY_OR_ARGUMENT, fail, log,
                    read_input_image)

FONT_PATH = CACHE_ROOT / "fonts" / "Pretendard-Bold-1.3.9.otf"
FONT_SHA256 = "2e91915fab54df71cc9598ebf608b2bdb54c6fe3c066ac61dff0bc44fca71cc7"
# WHY: both addresses hold the same file of the same release, the second one serves networks that cannot reach the first
FONT_URLS = (
    "https://raw.githubusercontent.com/orioncactus/pretendard/v1.3.9/packages/pretendard/dist/public/static/Pretendard-Bold.otf",
    "https://cdn.jsdelivr.net/npm/pretendard@1.3.9/dist/public/static/Pretendard-Bold.otf",
)
LETTER_CONTRAST = 60  # colour distance from the surface that counts as lettering
MIN_LETTER_SHARE = 0.005  # share of the box below which marks are noise
SIDE_MARGIN = 0.05  # share of the box width kept free on each side of the new text
SOFT_EDGE = 0.11  # share of the letter height around each letter that carries its soft edge
SEARCH_MARGIN = 12  # layout pixels added around a box, since a model places letters slightly off
SAME_ROLE = 1.3  # texts whose old letter heights differ less than this share one size
EMPTY_MARGIN = 0.08  # share of the box width kept free on each side in a box without letters
LABEL_HEIGHT = 0.42  # share of the box height a text takes on an empty panel
TITLE_HEIGHT = 0.8  # the same share where the box only marks a text on the open background
LINE_PITCH = 1.45  # distance between two lines of a text, in letter heights
MIN_FONT_SIZE = 7
DARK_TEXT, LIGHT_TEXT = (28, 36, 54), (255, 255, 255)
LUMINANCE = (0.299, 0.587, 0.114)
JPEG_QUALITY = 95
# WHY: the generation size is rounded to multiples of 16, which moves the ratio of the draft by a few percent
RATIO_TOLERANCE = 0.06
SUPERSAMPLE = 4  # letters are drawn larger and reduced, for smooth edges


@dataclass
class Lettering:
    """One text to replace: where it may go, where the old letters were and their colour."""

    text: str
    limit: tuple
    area: tuple
    color: np.ndarray
    role: tuple = ()  # what the draft says about it, empty without a caption

    @property
    def lines(self):
        return self.text.split("\n")

    @property
    def height(self):
        """Height of the letters in one line."""
        return (self.area[3] - self.area[1]) / (1 + (len(self.lines) - 1) * LINE_PITCH)


def read_surface(pixels):
    """Return the letter colour, the mask of the letters and the mask of what lies outside the surface."""
    surface = np.median(pixels.reshape(-1, 3), axis=0)
    distance = np.linalg.norm(pixels - surface, axis=2)
    marks = distance > LETTER_CONTRAST
    outside = touching_edge(marks)
    letters = marks & ~outside
    # WHY: a few stray pixels of a generated panel are no lettering, their colour and height would mislead the new text
    if letters.mean() < MIN_LETTER_SHARE:
        return None, np.zeros_like(letters), outside
    strongest = letters & (distance >= np.percentile(distance[letters], 60))
    return np.median(pixels[strongest], axis=0), letters, outside


def touching_edge(marks):
    """Return the marks connected to the edge of the box: outlines, rounded corners and neighbours."""
    reached = np.zeros_like(marks)
    reached[[0, -1], :], reached[:, [0, -1]] = marks[[0, -1], :], marks[:, [0, -1]]
    while True:
        grown = spread(reached, 1) & marks
        if (grown == reached).all():
            return reached
        reached = grown


def spread(mask, margin):
    """Grow a mask by `margin` pixels in every direction."""
    padded = np.pad(mask, margin)
    grown = padded.copy()
    for dy in range(-margin, margin + 1):
        for dx in range(-margin, margin + 1):
            grown |= np.roll(padded, (dy, dx), (0, 1))
    return grown[margin:-margin, margin:-margin]


def erase(pixels, letters, outside):
    """Fill the letters row by row from the surface beside them, which keeps soft shading."""
    margin = max(2, round(letters.any(1).sum() * SOFT_EDGE))
    hidden = spread(letters, margin) & ~outside
    surface = ~hidden & ~spread(outside, margin)
    columns = np.arange(pixels.shape[1])
    whole = np.median(pixels[surface], axis=0)
    filled = pixels.copy()
    for y in np.where(hidden.any(1))[0]:
        seen = surface[y]
        for channel in range(3):
            row = np.interp(columns, columns[seen], pixels[y, seen, channel]) if seen.any() else np.full(len(columns), whole[channel])
            filled[y, hidden[y], channel] = row[hidden[y]]
    return filled


def take_away(pixels, box, text, place):
    """Erase the old letters in the box from `pixels` and describe the text that replaces them.

    `place` is the box as it was asked for, `box` may reach further to catch letters that were drawn slightly off.
    """
    x0, y0, x1, y1 = box
    part = pixels[y0:y1, x0:x1]
    color, letters, outside = read_surface(part)
    margin = round((x1 - x0) * SIDE_MARGIN)
    limit = (x0 + margin, y0, x1 - margin, y1)
    if not letters.any():
        if text is None:
            fail(EXIT_QUERY_OR_ARGUMENT, "no letters in the box %s, draw it around the whole text and some surface" % (box,))
        return empty_lettering(pixels, place, text)
    pixels[y0:y1, x0:x1] = erase(part, letters, outside)
    rows, columns = np.where(letters.any(1))[0], np.where(letters.any(0))[0]
    area = (x0 + columns[0], y0 + rows[0], x0 + columns[-1] + 1, y0 + rows[-1] + 1)
    if text and "\n" in text:
        # WHY: old letters on fewer lines would squeeze the new lines into their height, the panel has room for them
        panel = y0 + np.where(outside.mean(1) < 0.5)[0]
        room = empty_lettering(pixels, (place[0], max(place[1], panel[0]), place[2], min(place[3], panel[-1] + 1)), text).area
        area = (area[0], min(area[1], room[1]), area[2], max(area[3], room[3]))
    return Lettering(text, limit, area, color)


def empty_lettering(pixels, place, text):
    """A text for a box without letters: centred, in the darker or lighter colour that stands out from the surface."""
    x0, y0, x1, y1 = place
    surface = np.median(pixels[y0:y1, x0:x1].reshape(-1, 3), axis=0)
    color = DARK_TEXT if surface @ np.array(LUMINANCE) > 128 else LIGHT_TEXT
    beside = pixels[y0:y1, [max(x0 - SEARCH_MARGIN, 0), min(x1 + SEARCH_MARGIN, pixels.shape[1]) - 1]]
    open_background = np.linalg.norm(np.median(beside.reshape(-1, 3), axis=0) - surface) < LETTER_CONTRAST
    # WHY: a label of several lines takes more of its panel, up to the share of a title
    share = TITLE_HEIGHT if open_background else min(TITLE_HEIGHT, LABEL_HEIGHT * (text.count("\n") + 1))
    spare, margin = round((y1 - y0) * (1 - share) / 2), round((x1 - x0) * EMPTY_MARGIN)
    return Lettering(text, (x0 + margin, y0, x1 - margin, y1), (x0, y0 + spare, x1, y1 - spare), np.array(color, dtype=float))


def largest_size(path, lettering):
    """Return the largest font size that keeps every line within the old letter height and the box width."""
    width = (lettering.limit[2] - lettering.limit[0]) * SUPERSAMPLE
    height = lettering.height * SUPERSAMPLE

    def fits(size):
        boxes = [ImageFont.truetype(path, size).getbbox(line) for line in lettering.lines]
        return all(right - left <= width and bottom - top <= height for left, top, right, bottom in boxes)

    size = next((size for size in range(round(height * 2), MIN_FONT_SIZE - 1, -1) if fits(size)), None)
    if size is None:
        fail(EXIT_QUERY_OR_ARGUMENT, "the box is too small for the text %r" % lettering.text)
    return size


def group_by_role(letterings):
    """Group the texts that share one size: those the draft describes alike, the rest by similar letter height.

    WHY: letters of a model vary in height between panels of one kind, so height alone can split them.
    """
    alike = Counter(item.role for item in letterings if item.role)
    described, others = {}, []
    for item in sorted(letterings, key=lambda item: item.height):
        if alike[item.role] > 1:
            described.setdefault(item.role, []).append(item)
        elif others and item.height <= others[-1][0].height * SAME_ROLE:
            others[-1].append(item)
        else:
            others.append([item])
    return [*described.values(), *others]


def draw(image, lettering, font, align):
    """Draw the text on the image where the old lettering was, kept inside the box."""
    x0, y0, x1, y1 = lettering.area
    # WHY: the letters are drawn on an enlarged canvas, one of the area alone keeps memory small for a large image
    reach = y1 - y0
    frame = (max(lettering.limit[0] - SEARCH_MARGIN, 0), max(y0 - reach, 0),
             min(lettering.limit[2] + SEARCH_MARGIN, image.width), min(y1 + reach, image.height))
    near, far = (lettering.limit[0] - frame[0]) * SUPERSAMPLE, (lettering.limit[2] - frame[0]) * SUPERSAMPLE
    # WHY: the capital height is used for the vertical centre, so texts of one size share a baseline rule
    _, top, _, bottom = font.getbbox("가" if any("가" <= c <= "힣" for c in lettering.text) else "H")
    pitch = (bottom - top) * LINE_PITCH
    first = ((y0 + y1) / 2 - frame[1]) * SUPERSAMPLE - (top + bottom) / 2 - pitch * (len(lettering.lines) - 1) / 2
    cover = Image.new("L", ((frame[2] - frame[0]) * SUPERSAMPLE, (frame[3] - frame[1]) * SUPERSAMPLE), 0)
    for index, line in enumerate(lettering.lines):
        left, _, right, _ = font.getbbox(line)
        centred = ((x0 + x1) / 2 - frame[0]) * SUPERSAMPLE - (right - left) / 2
        # WHY: the new text can be longer than the old one, and centring it on the old one would leave the box
        start = near if align == "left" else max(near, min(centred, far - (right - left)))
        ImageDraw.Draw(cover).text((start - left, first + pitch * index), line, font=font, fill=255)
    color = tuple(int(round(channel)) for channel in lettering.color)
    size = (frame[2] - frame[0], frame[3] - frame[1])
    image.paste(Image.new("RGB", size, color), frame[:2], cover.resize(size, Image.LANCZOS))


def replace_texts(image, texts, font_path, align="center", color=None):
    """Replace the lettering of every (box, text, place, role), or only erase it where the text is None."""
    pixels = np.asarray(image.convert("RGB"), dtype=float).copy()
    letterings = []
    for box, text, place, role in texts:
        letterings.append(take_away(pixels, box, text, place))
        letterings[-1].role = role
    if color:
        for item in letterings:
            item.color = np.array(color, dtype=float)
    result = Image.fromarray(pixels.round().clip(0, 255).astype("uint8"))
    for group in group_by_role([item for item in letterings if item.text is not None]):
        font = ImageFont.truetype(font_path, min(largest_size(font_path, item) for item in group))
        for item in group:
            draw(result, item, font, align)
    return result


def read_layout(path, size):
    """Return the (box, text, place, role) of every text in a layout draft with top-left `xyxy` pixel boxes.

    WHY: a file with measured boxes of an image without a draft works as well, so only the fields used here are read.
    """
    try:
        layout = json.loads(Path(path).read_text(encoding="utf-8"))
        canvas = (layout["width"], layout["height"])
        items = [(item["text"], item["bbox"], item.get("caption")) for item in layout["items"] if item["label"] == "text"]
    except (OSError, ValueError, KeyError, TypeError) as error:
        fail(EXIT_QUERY_OR_ARGUMENT, "layout %s needs width, height, and items with label, text, and bbox (%r)" % (path, error))
    if not items:
        fail(EXIT_QUERY_OR_ARGUMENT, "layout %s has no text item" % path)
    scale = (size[0] / canvas[0], size[1] / canvas[1])
    if abs(scale[0] / scale[1] - 1) > RATIO_TOLERANCE:
        log("the image has another ratio than the layout, measure the boxes again if it was cropped or trimmed")

    def scaled(box):
        return tuple(round(edge * scale[index % 2]) for index, edge in enumerate(box))

    entries = []
    for text, box, caption in items:
        x0, y0 = max(box[0] - SEARCH_MARGIN, 0), max(box[1] - SEARCH_MARGIN, 0)
        x1, y1 = min(box[2] + SEARCH_MARGIN, canvas[0]), min(box[3] + SEARCH_MARGIN, canvas[1])
        role = (caption, box[3] - box[1]) if caption else ()
        entries.append((scaled((x0, y0, x1, y1)), text, scaled(box), role))
    return entries


def default_font():
    """The pinned font, downloaded when missing. Returns its path as text, the form Pillow takes on every system."""
    if FONT_PATH.is_file():
        return str(FONT_PATH)
    FONT_PATH.parent.mkdir(parents=True, exist_ok=True)
    for url in FONT_URLS:
        try:
            with urllib.request.urlopen(url) as reply:
                data = reply.read()
        except OSError as error:
            log("font download failed at %s (%s)" % (url, error))
            continue
        if hashlib.sha256(data).hexdigest() != FONT_SHA256:
            fail(EXIT_INTEGRITY_FAILURE, "font SHA-256 mismatch at %s" % url)
        FONT_PATH.write_bytes(data)
        return str(FONT_PATH)
    fail(EXIT_NETWORK_FAILURE, "the font could not be downloaded, give a font file with --font")


def checked_font(path):
    try:
        ImageFont.truetype(path, MIN_FONT_SIZE)
    except OSError as error:
        fail(EXIT_QUERY_OR_ARGUMENT, "cannot read the font %s (%s), give a TTF or OTF file" % (path, error))
    return path


def box_argument(text):
    try:
        box = tuple(int(edge) for edge in text.split(","))
    except ValueError:
        box = ()
    if len(box) != 4 or box[0] >= box[2] or box[1] >= box[3]:
        raise argparse.ArgumentTypeError("box must be x0,y0,x1,y1 with x0<x1 and y0<y1")
    return box


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("source")
    parser.add_argument("target")
    where = parser.add_mutually_exclusive_group(required=True)
    where.add_argument("--layout", help="the layout draft the prompt was written with, replaces every text")
    where.add_argument("--box", type=box_argument, help="x0,y0,x1,y1 in pixels")
    parser.add_argument("--text", help="with --box: the new text, \\n starts a new line, left out to erase the letters only")
    parser.add_argument("--font", help="font file that covers every character, default: Pretendard Bold")
    parser.add_argument("--align", choices=["center", "left"], default="center", help="left starts at the left edge of the box, for lists")
    parser.add_argument("--color", type=ImageColor.getrgb, help="colour of the new text, default: the colour of the old letters")
    args = parser.parse_args()
    if args.layout and args.text:
        parser.error("--text goes only with --box, a layout holds its own texts")
    # WHY: the same reading as grid_measure.py, so a box measured there fits here
    image = read_input_image(args.source)
    if args.box and (min(args.box) < 0 or args.box[2] > image.width or args.box[3] > image.height):
        fail(EXIT_QUERY_OR_ARGUMENT, "box %s reaches outside the image of %dx%d" % (args.box, *image.size))
    text = args.text.replace("\\n", "\n") if args.text else None
    texts = read_layout(args.layout, image.size) if args.layout else [(args.box, text, args.box, ())]
    font = checked_font(args.font or default_font()) if args.layout or text else None
    replace_texts(image, texts, font, args.align, args.color).save(args.target, quality=JPEG_QUALITY)
    print(json.dumps({"path": args.target, "texts": [entry[1] for entry in texts], "font": font}, ensure_ascii=False))
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
