#!/usr/bin/env python3
"""screenshots.py <first version's program, or -> <this program> <folder>

Draws comparisons as PNG: the first version on the left and this one on the
right, and for every part all of its techniques on one sheet. The pictures are
simulated: DejaVu Sans Mono in cells of 10 by 20 pixels. With - only the sheets
of techniques are made. Times are seconds into a part, because parts that came
later have moved the others.
"""
import pathlib
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFont

import picture

PAIRS = [
    ("1-titles", "Titles", 55), ("1-titles-code", "Titles", 63), ("2-ships", "Ships", 4.1),
    ("3-explosion", "Explosion", 1.6), ("3-title", "Explosion", 8), ("4-glass-floor", "Glass bodies", 9.6),
    ("4-glass-bodies", "Glass bodies", 24.6), ("5-dot-tunnel", "Dot tunnel", 9.5), ("6-plasma", "Plasma", 22.3),
    ("6-plasma-first", "Plasma", 7.3), ("7-plasma-cube", "Plasma cube", 19.6), ("8-city", "City", 40.1),
    ("8-city-street", "City", 16.1), ("8-city-letters", "City", 52.1), ("9-end", "End", 4.4),
]
BEST = ["1-titles-code", "2-ships", "4-glass-bodies", "7-plasma-cube", "8-city", "8-city-street"]
SHEETS = [
    ("1-titles", "12b"), ("2-ships", "12mb"), ("3-explosion", "12mb"), ("3-title", "2mb"),
    ("4-glass-bodies", "12mb"), ("5-dot-tunnel", "12"), ("6-plasma", "12b"),
    ("7-plasma-cube", "12mb"), ("8-city", "12mb"), ("9-end", "12b"),
]
# Parts that the first version did not have.
LATER = [
    ("circles", "Circles", 6, "12mb"), ("bars", "Bars and troll", 6.43, "12mb"), ("troll", "Bars and troll", 34, "12mb"),
    ("forest", "Forest scroller", 7, "12mb"), ("lens", "Lens", 8.3, "12mb"), ("rotozoomer", "Rotozoomer", 4, "12mb"),
    ("jumping-picture", "Jumping picture", 1.45, "12b"),
]
LOOKS = {"1": ("1", "the chosen technique"), "2": ("2", "second technique"),
         "m": ("mosaic", "Mosaic"), "b": ("blocks", "blocks")}
FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)


def start(program, part):
    """Seconds from the start of the show to the part."""
    text = subprocess.run([program, "--list"], capture_output=True, text=True, check=True).stdout
    return next(float(line.split()[1]) for line in text.splitlines() if line.endswith(" " + part))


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
times = {name: start(new, part) + time for name, part, time in PAIRS}
for name, part, time, looks in LATER:
    times[name] = start(new, part) + time
if old != "-":
    before = {name: start(old, part) + time for name, part, time in PAIRS}
    jobs = [(name, "100x30") for name in before]
    jobs += [(name, size) for size in ("80x24", "200x60") for name in BEST]
    for name, size in jobs:
        ending = "" if size == "100x30" else f"-{size}"
        sheet([(f"first version, {size}", still(old, before[name], size, *full)),
               (f"text version, {size}", still(new, times[name], size, *full, *wedges))],
              2, folder / f"{name}{ending}.png")
for name, looks in SHEETS + [(name, looks) for name, _, _, looks in LATER]:
    sheet([(LOOKS[look][1], still(new, times[name], "100x30", *full, *wedges, "--look", LOOKS[look][0])) for look in looks],
          2, folder / f"techniques-{name}.png")
# What is left of the best ones without wedges, with 256 colours and without.
for name in ("2-ships", "3-title", "7-plasma-cube", "8-city", "lens", "forest"):
    sheet([("full colour, wedges", still(new, times[name], "100x30", *full, *wedges)),
           ("full colour, no wedges in the font", still(new, times[name], "100x30", *full, "--mosaic", "off")),
           ("256 colours", still(new, times[name], "100x30", "--colours", "256", *wedges)),
           ("no colour", still(new, times[name], "100x30", "--colours", "none", "--mosaic", "off"))],
          2, folder / f"fallbacks-{name}.png")
