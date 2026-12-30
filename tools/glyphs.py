#!/usr/bin/env python3
"""glyphs.py <file>: measures how much of a terminal cell every character
covers, and where, and writes data/glyphs.dat.

A cell is divided into 4 by 8 fields. Each number is the mean over the usual
monospace fonts below, drawn large and with the font's own line height, which
is how terminals lay out their cells; a font without the character is left out.
Also prints the characters by weight.
Format: count, then for each character its code (4 bytes) and 32 fields.
"""
import struct
import sys

import numpy as np
from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFont

FONTS = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",  # also Menlo, Bitstream Vera
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    "/usr/share/fonts/truetype/ubuntu/UbuntuMono[wght].ttf",
    "/usr/share/fonts/truetype/noto/NotoMono-Regular.ttf",
]
WIDE, HIGH, SIZE = 4, 8, 128
CHARACTERS = [chr(c) for c in range(32, 127)] + list("·─│┌┐└┘├┤┬┴┼═║╬")


def measure(font, char):
    up, down = font.getmetrics()
    box = Image.new("L", (round(font.getlength("M")), up + down))
    ImageDraw.Draw(box).text((0, 0), char, fill=255, font=font)
    fields = box.resize((WIDE * 16, HIGH * 16), Image.BOX)
    return np.asarray(fields, float).reshape(HIGH, 16, WIDE, 16).mean((1, 3)) / 255


out = [struct.pack("<I", len(CHARACTERS))]
weights = []
fonts = [(ImageFont.truetype(name, SIZE), TTFont(name).getBestCmap()) for name in FONTS]
for char in CHARACTERS:
    drawn = np.array([measure(font, char) for font, known in fonts if ord(char) in known])
    weights.append((drawn.mean(), np.ptp(drawn.mean((1, 2))), char))
    out.append(struct.pack("<I", ord(char)) + bytes((drawn.mean(0) * 255).round().astype(np.uint8).ravel()))
open(sys.argv[1], "wb").write(b"".join(out))
for weight, spread, char in sorted(weights):
    print(f"{char} {weight:.3f} (fonts differ by {spread:.3f})")
