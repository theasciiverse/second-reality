#!/usr/bin/env python3
"""Draws what a terminal shows after reading a file of output, as a PNG.

usage: python3 tools/picture.py <cols>x<rows> <output of the program> <png>

Blocks and Braille dots are drawn exactly; other letters use DejaVu Sans Mono.
"""
import re
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

CW, CH = 10, 20
BLOCKS = dict(zip(" ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█", range(16)))
DOTS = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)]
LEVELS = [0, 95, 135, 175, 215, 255]
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"


def palette(i):
    if i >= 232:
        return (8 + 10 * (i - 232),) * 3
    i -= 16
    return LEVELS[i // 36], LEVELS[i // 6 % 6], LEVELS[i % 6]


def screen(text, cols, rows):
    fg, bg = (200, 200, 200), (0, 0, 0)
    cells = [[(" ", fg, bg)] * cols for _ in range(rows)]
    r = c = 0
    for m in re.finditer(r"\x1b\[([?0-9;]*)([a-zA-Z])|\x1b[^\[]|([^\x1b])", text):
        args, kind, char = m.groups()
        if char:
            if char >= " " and r < rows and c < cols:
                cells[r][c] = (char, fg, bg)
                c += 1
        elif kind == "H":
            r, c = [int(v or 1) - 1 for v in (args.split(";") + ["1"])[:2]] if args else (0, 0)
        elif kind == "J":
            cells = [[(" ", fg, bg)] * cols for _ in range(rows)]
        elif kind == "m":
            v = [int(x or 0) for x in args.split(";")]
            i = 0
            while i < len(v):
                if v[i] == 0:
                    fg, bg = (200, 200, 200), (0, 0, 0)
                elif v[i] in (38, 48):
                    n = 5 if v[i + 1] == 2 else 3
                    rgb = tuple(v[i + 2 : i + 5]) if n == 5 else palette(v[i + 2])
                    if v[i] == 38:
                        fg = rgb
                    else:
                        bg = rgb
                    i += n - 1
                i += 1
    return cells


def draw(cells):
    rows, cols = len(cells), len(cells[0])
    out = np.zeros((rows * CH, cols * CW, 3), np.uint8)
    letters = []
    for r, line in enumerate(cells):
        for c, (char, fg, bg) in enumerate(line):
            box = out[r * CH : (r + 1) * CH, c * CW : (c + 1) * CW]
            box[:] = bg
            if char in BLOCKS:
                for i in range(4):
                    if BLOCKS[char] >> i & 1:
                        y, x = i // 2 * CH // 2, i % 2 * CW // 2
                        box[y : y + CH // 2, x : x + CW // 2] = fg
            elif 0x2800 <= ord(char) < 0x2900:
                for i, (x, y) in enumerate(DOTS):
                    if ord(char) >> i & 1:
                        box[y * 5 + 1 : y * 5 + 4, x * 5 + 1 : x * 5 + 4] = fg
            else:
                letters.append((r, c, char, fg))
    image = Image.fromarray(out)
    pen, font = ImageDraw.Draw(image), ImageFont.truetype(FONT, 16)
    for r, c, char, fg in letters:
        pen.text((c * CW, r * CH), char, fill=fg, font=font)
    return image


if __name__ == "__main__":
    cols, rows = map(int, sys.argv[1].split("x"))
    text = open(sys.argv[2], encoding="utf-8", errors="replace").read()
    draw(screen(text, cols, rows)).save(sys.argv[3])
