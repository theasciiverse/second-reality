#!/usr/bin/env python3
"""screenshots.py <program> <folder>: draws one picture of every part as PNG."""
import pathlib
import subprocess
import sys

import picture

SHOTS = [
    ("1-titles", 55, "100x30", "true"), ("2-ships", 98, "100x30", "true"),
    ("3-explosion", 105.6, "100x30", "true"), ("3-title", 112, "100x30", "true"),
    ("4-glass-bodies", 140, "100x30", "true"), ("4-glass-floor", 123.5, "100x30", "true"),
    ("5-dot-tunnel", 162, "100x30", "true"), ("6-plasma", 190, "100x30", "true"),
    ("7-plasma-cube", 225, "100x30", "true"), ("8-city", 274, "100x30", "true"),
    ("8-city-street", 250, "100x30", "true"), ("8-city-letters", 286, "100x30", "true"),
    ("small-ships", 98, "80x24", "true"), ("small-titles", 63, "80x24", "true"),
    ("large-ships", 98, "200x60", "true"), ("large-title", 112, "200x60", "true"),
    ("large-dot-tunnel", 165, "200x60", "true"), ("large-city", 274, "200x60", "true"),
    ("256-ships", 98, "100x30", "256"), ("256-plasma-cube", 225, "100x30", "256"),
    ("256-city", 250, "100x30", "256"),
]
program, folder = sys.argv[1], pathlib.Path(sys.argv[2])
for name, time, size, colours in SHOTS:
    cols, rows = map(int, size.split("x"))
    text = subprocess.run([program, "--colours", colours, "--still", str(time), size],
                          capture_output=True, text=True, check=True).stdout
    picture.draw(picture.screen(text, cols, rows)).save(folder / f"{name}.png")
