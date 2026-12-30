#!/usr/bin/env python3
"""screenshots.py <first version's program> <this program> <folder>

Draws comparisons as PNG: the first version on the left and this one on the
right, and for every part all of its techniques on one sheet. The pictures are
simulated: DejaVu Sans Mono in cells of 10 by 20 pixels.
"""
import pathlib
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFont

import picture

PAIRS = [
    ("1-titles", 55), ("1-titles-code", 63), ("2-ships", 98), ("3-explosion", 105.6), ("3-title", 112),
    ("4-glass-floor", 125), ("4-glass-bodies", 140), ("5-dot-tunnel", 162), ("6-plasma", 190),
    ("6-plasma-first", 175), ("7-plasma-cube", 225), ("8-city", 274), ("8-city-street", 250),
    ("8-city-letters", 286), ("9-end", 294),
]
BEST = ["1-titles-code", "2-ships", "4-glass-bodies", "7-plasma-cube", "8-city", "8-city-street"]
SHEETS = [
    ("1-titles", 55, "12b"), ("2-ships", 98, "12mb"), ("3-explosion", 105.6, "12mb"), ("3-title", 112, "2mb"),
    ("4-glass-bodies", 140, "12mb"), ("5-dot-tunnel", 162, "12"), ("6-plasma", 190, "12b"),
    ("7-plasma-cube", 225, "12mb"), ("8-city", 274, "12mb"), ("9-end", 294, "12b"),
]
LOOKS = {"1": ("1", "the chosen technique"), "2": ("2", "second technique"),
         "m": ("mosaic", "Mosaic"), "b": ("blocks", "blocks")}
FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)


def still(program, time, size, *options):
    cols, rows = map(int, size.split("x"))
    text = subprocess.run([program, *options, "--still", str(time), size],
                          capture_output=True, text=True, check=True).stdout
    return picture.draw(picture.screen(text, cols, rows))


def sheet(images, across, path):
    """Pictures with a caption each, side by side in rows."""
    wide, high = images[0][1].size
    down = -(-len(images) // across)
    out = Image.new("RGB", (across * (wide + 8) - 8, down * (high + 28)), (48, 48, 56))
    draw = ImageDraw.Draw(out)
    for i, (caption, image) in enumerate(images):
        x, y = i % across * (wide + 8), i // across * (high + 28)
        draw.text((x + 6, y + 4), caption, (230, 230, 240), FONT)
        out.paste(image, (x, y + 28))
    out.save(path, optimize=True)
    print(path)


old, new, folder = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
full, wedges = ("--colours", "true"), ("--mosaic", "on")
times = dict(PAIRS)
jobs = [(name, "100x30") for name, _ in PAIRS]
jobs += [(name, size) for size in ("80x24", "200x60") for name in BEST]
for name, size in jobs:
    ending = "" if size == "100x30" else f"-{size}"
    sheet([(f"first version, {size}", still(old, times[name], size, *full)),
           (f"text version, {size}", still(new, times[name], size, *full, *wedges))],
          2, folder / f"{name}{ending}.png")
for name, time, looks in SHEETS:
    sheet([(LOOKS[look][1], still(new, time, "100x30", *full, *wedges, "--look", LOOKS[look][0])) for look in looks],
          2, folder / f"techniques-{name}.png")
# What is left of the best ones without wedges, with 256 colours and without.
for name in ("2-ships", "3-title", "7-plasma-cube", "8-city"):
    sheet([("full colour, wedges", still(new, times[name], "100x30", *full, *wedges)),
           ("full colour, no wedges in the font", still(new, times[name], "100x30", *full, "--mosaic", "off")),
           ("256 colours", still(new, times[name], "100x30", "--colours", "256", *wedges)),
           ("no colour", still(new, times[name], "100x30", "--colours", "none", "--mosaic", "off"))],
          2, folder / f"fallbacks-{name}.png")
