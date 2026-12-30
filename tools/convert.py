#!/usr/bin/env python3
"""Converts the data of the 1993 demo into the files in data/.

usage: python3 -I tools/convert.py <folder of the original source> data

Reads only. Nothing from the original folder is run.
Picture format: "PIC1", width and height as u16, 768 palette bytes (0 to 63),
one byte per pixel.
"""
import re
import struct
import sys
from pathlib import Path


def ilbm(path):
    d = path.read_bytes()
    assert d[:4] == b"FORM", path
    kind, p, pal = d[8:12], 12, None
    while p + 8 <= len(d):
        tag, n = d[p : p + 4], struct.unpack(">I", d[p + 4 : p + 8])[0]
        c = d[p + 8 : p + 8 + n]
        p += 8 + n + (n & 1)
        if tag == b"BMHD":
            w, h, _, _, planes, mask, comp = struct.unpack(">HHhhBBB", c[:11])
        elif tag == b"CMAP":
            pal = bytes(x >> 2 for x in c).ljust(768, b"\0")
        elif tag == b"BODY":
            body = c
    wide = w + (w & 1) if kind == b"PBM " else (w + 15) // 16 * 2 * (planes + (mask == 1))
    out, i = bytearray(), 0
    if comp:
        while i < len(body) and len(out) < wide * h:
            b = body[i]
            i += 1
            if b < 128:
                out += body[i : i + b + 1]
                i += b + 1
            elif b > 128:
                out += bytes([body[i]]) * (257 - b)
                i += 1
    else:
        out = bytearray(body)
    out = bytes(out).ljust(wide * h, b"\0")
    if kind == b"PBM ":
        return w, h, pal, b"".join(out[y * wide : y * wide + w] for y in range(h))
    step = (w + 15) // 16 * 2
    px = bytearray(w * h)
    for y in range(h):
        for k in range(planes):
            line = out[y * wide + k * step :]
            for x in range(w):
                px[y * w + x] |= (line[x >> 3] >> (7 - (x & 7)) & 1) << k
    return w, h, pal, bytes(px)


def numbers(path):
    """The numbers of an assembler data list."""
    return [int(n) for n in re.findall(r"-?\d+", re.sub(r";.*", "", path.read_text("latin1")))]


def picture(path, w, h, pal, px):
    assert len(px) == w * h and len(pal) == 768, path
    path.write_bytes(b"PIC1" + struct.pack("<HH", w, h) + pal + px)


def packed(path):
    """A picture in the original's own packed format, as READP.C reads it."""
    d = path.read_bytes()
    _, w, h, colours, start = struct.unpack("<5H", d[:10])
    rows, p = bytearray(), start * 16
    for _ in range(h):
        end = p + 2 + struct.unpack("<H", d[p : p + 2])[0]
        p, row = p + 2, bytearray()
        while p < end:
            if d[p] & 128:
                row += bytes([d[p + 1]]) * (d[p] & 127)
                p += 2
            else:
                row.append(d[p])
                p += 1
        rows += row[:w].ljust(w, b"\0")
    return w, h, d[16 : 16 + colours * 3].ljust(768, b"\0"), bytes(rows)


def cut(w, h, pal, px, left, right):
    """The columns from left to right of a picture."""
    return right - left, h, pal, b"".join(px[y * w + left : y * w + right] for y in range(h))


def hill(folder):
    """Where the scroller's text lies on the hill: for every pixel of the
    screen the text's column and line, or 255 where a leaf or nothing is. The
    original has it the other way round, in three lists by turns."""
    out = bytearray(b"\xff" * 320 * 200 * 2)
    for n in (1, 2, 3):
        d = (folder / f"POS{n}.DAT").read_bytes()
        words = iter(struct.unpack(f"<{len(d) // 2}H", d))
        for place in range(237 * 31):
            for _ in range(next(words)):
                at = next(words)
                out[at * 2 : at * 2 + 2] = bytes([place % 237, place // 237])
    return bytes(out)


def module(d, texts_out, tempo):
    """A plain S3M: patterns unscrambled, private instrument texts blanked."""
    d = bytearray(d)
    orders, instruments, patterns = struct.unpack("<3H", d[32:38])
    at = 96 + orders
    for n in range(instruments):
        p = struct.unpack("<H", d[at + 2 * n : at + 2 * n + 2])[0] * 16
        if n + 1 in texts_out:
            d[p + 48 : p + 76] = bytes(28)
    at += 2 * instruments
    for n in range(patterns):
        p = struct.unpack("<H", d[at + 2 * n : at + 2 * n + 2])[0] * 16
        if p == 0:
            continue
        size = struct.unpack("<H", d[p : p + 2])[0]
        for k in range(2, size):
            d[p + k] ^= (k ^ (k << 2)) & 255
        assert d[p + size - 1] == 0
    if tempo:
        d[50] = tempo
    return bytes(d)


def glyphs(w, h, px):
    """Cuts the font sheet at its empty columns, as the original does."""
    order = "ABCDEFGHIJKLMNOPQRSTUVWXabcdefghijklmnopqrstuvwxyz0123456789"
    used = [any(px[y * w + x] & 3 for y in range(h)) for x in range(w)]
    out, x = bytearray(), 0
    for letter in order:
        while not used[x]:
            x += 1
        start = x
        while x < w and used[x]:
            x += 1
        out += struct.pack("<cHB", letter.encode(), start, x - start)
    return struct.pack("<H", len(order)) + bytes(out), x


def rows_packed(d):
    """The picture format of READP.C: every line packed by itself."""
    _, w, h, colours, at = struct.unpack("<5H", d[:10])
    out, p = bytearray(), at * 16
    for _ in range(h):
        end = p + 2 + struct.unpack("<H", d[p : p + 2])[0]
        line, p = bytearray(), p + 2
        while p < end:
            if d[p] & 128:
                line += bytes([d[p + 1]]) * (d[p] & 127)
                p += 2
            else:
                line.append(d[p])
                p += 1
        out += line.ljust(w, b"\0")[:w]
    return w, h, d[16 : 16 + colours * 3].ljust(768, b"\0"), bytes(out)


def unpacked(path):
    """The content of a program packed with PKLITE 1.14, large model. Some
    pictures and texts of the credits exist only there: the ones beside the
    source are older, with a placeholder among them."""
    f = path.read_bytes()
    s = f[struct.unpack("<H", f[8:10])[0] * 16 :]
    tables = s.index(bytes((4, 0, 5, 6, 7)))
    lengths, distances = [s[tables + n :] for n in (0, 0xB, 0x16)], s[tables + 0x26 :]
    code = s.index(bytes((0xFD, 0x8C, 0xDB, 0x53, 0x83, 0xC3)))
    at = s[code + 6] * 16 - 0x100
    bits, left, at = struct.unpack("<H", s[at : at + 2])[0], 16, at + 2

    def bit(value=0):
        nonlocal bits, left, at
        value, bits, left = value * 2 + (bits & 1), bits >> 1, left - 1
        if left == 0:
            bits, left, at = struct.unpack("<H", s[at : at + 2])[0], 16, at + 2
        return value

    def byte():
        nonlocal at
        at += 1
        return s[at - 1]

    out = bytearray()
    while True:
        if not bit():
            out.append(byte())
            continue
        n = bit(bit())
        if n < 2:
            n = bit(n)
            table = 0
            if n:
                n = bit(n)
                n = bit(n) if n >= 5 else n
                while n > 12 and table < 2:
                    table += 1
                    n = bit(n & 3)
                    n = bit(n) if n >= 5 else n
            n = lengths[table][n]
            if n == 25:
                more = byte()
                if more == 255:
                    return bytes(out)
                if more == 254:
                    continue
                n += more
        far = 0
        if n != 2 and not bit():
            far = bit(bit(bit()))
            for limit in (2, 8, 0x17):
                if far < limit:
                    far = distances[far]
                    break
                far = bit(far)
            else:
                far &= 0xDF
        far = far * 256 + byte()
        for _ in range(n):
            out.append(out[-far])


def credits(d):
    """The pictures of the credits, and their lines of text."""
    head = struct.pack("<4H", 0xFCFC, 160, 100, 256)
    places = [m.start() for m in re.finditer(re.escape(head), d)]
    pictures = [d[p + 16 : p + 784 + 160 * 100] for p in places]
    at = d.index(b"GRAPHICS - MARVEL\0")
    cards, lines = [], []
    while len(cards) < len(pictures):
        end = d.index(b"\0", at)
        line = d[at:end].decode()
        at = end + 1
        if line:
            lines.append(line)
        elif lines:
            cards.append(lines)
            lines = []
    return b"".join(pictures), "\n\n".join("\n".join(card) for card in cards) + "\n"


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    # The program was built from these lists, whose text colours and letters
    # are newer than the picture files.
    listed = bytes(numbers(src / "ALKU/HOI.IN0") + numbers(src / "ALKU/HOI.IN1")[:-1])
    w, h, pal, px = 640, 200, listed[16:784], listed[784:]
    picture(dst / "horizon.pic", w, 150, pal, px[: w * 150])
    w, h, px = 1500, 30, bytes(numbers(src / "ALKU/FONA.INC")[: 1500 * 30])
    table, end = glyphs(w, h, px)
    (dst / "font.map").write_bytes(table)
    # The rest of the sheet holds signs and a company logo, which stay out.
    picture(dst / "font.pic", end, h, pal, b"".join(px[y * w : y * w + end] for y in range(h)))
    for name, folder in (("U2A", "ships"), ("U2E", "city")):
        for f in sorted((src / "VISU/C/SCENE").glob(name + ".0*")):
            if f.suffix != ".0AA":
                (dst / folder / f.suffix[1:].lower()).write_bytes(f.read_bytes())
    (dst / "blast.ani").write_bytes((src / "PAM/OUT.ANI").read_bytes())
    (dst / "blast.pal").write_bytes((src / "PAM/PAL.PAL").read_bytes())
    picture(dst / "title.pic", *ilbm(src / "BEG/SRTITLE.LBM"))
    d = (src / "GLENZ/FC.UH").read_bytes()
    picture(dst / "floor.pic", 320, 108, d[16:784], d[784 : 784 + 320 * 108])
    (dst / "tunnel.dat").write_bytes((src / "TUNNELI/TUNNEL.DAT").read_bytes())
    (dst / "path.dat").write_bytes((src / "TUNNELI/SINIT.DAT").read_bytes())
    (dst / "spline.dat").write_bytes(struct.pack("<1024h", *numbers(src / "PLZPART/SPLINE.INC")))
    picture(dst / "troll.pic", *packed(src / "TECHNO/TROLL.UP"))
    d = (src / "FOREST/HILLBACK.CLX").read_bytes()
    picture(dst / "forest.pic", 320, 200, d[10:778], d[778:])
    (dst / "forest.map").write_bytes(hill(src / "FOREST"))
    d = (src / "FOREST/O2.SCI").read_bytes()
    picture(dst / "scroll.pic", 640, 31, d[10:778], d[778 : 778 + 640 * 31])
    d = (src / "LENS/LENS.EXB").read_bytes()
    picture(dst / "face.pic", 320, 200, d[16:784], d[784:])
    # The glass: 150 by 120 pixels, 1 clear, 2 and 3 with a shine, 4 the rim.
    d = (src / "LENS/LENS.U").read_bytes()
    (dst / "lens.dat").write_bytes(b"".join(d[y * 320 : y * 320 + 150] for y in range(120)))
    # Two paths: the glass (x, y) and the turning picture (x, y, step x, y).
    (dst / "lens.pth").write_bytes((src / "LENS/LENS.EXP").read_bytes())
    # The original takes these columns of the picture.
    picture(dst / "jelly.pic", *cut(*packed(src / "JPLOGO/ICEKNGDM.UP"), 70, 254))
    (dst / "music0.s3m").write_bytes(module((src / "MAIN/MUSIC0.S3M").read_bytes(), range(38, 45), 0x78))
    (dst / "music1.s3m").write_bytes(module((src / "MAIN/MUSIC1.S3M").read_bytes(), (), 0))
    d = (src / "WATER/BKG.CLX").read_bytes()
    picture(dst / "water.pic", 320, 200, d[10:778], d[778:])
    d = (src / "WATER/MIEKKA.SCI").read_bytes()
    picture(dst / "sword.pic", 400, 34, d[10:778], d[778 : 778 + 400 * 34])
    (dst / "mirror.dat").write_bytes(b"".join((src / f"WATER/WAT{n}.DAT").read_bytes() for n in (1, 2, 3)))
    waves = [struct.unpack("<32768h", (src / f"COMAN/W{n}DTA.BIN").read_bytes()) for n in (1, 2)]
    (dst / "waves.dat").write_bytes(struct.pack("<65536b", *waves[0], *waves[1]))
    picture(dst / "endlogo.pic", *rows_packed((src / "END/PIC.UH").read_bytes()))
    pictures, lines = credits(unpacked(src / "MAIN/DATA/CRED.EXE"))
    (dst / "credits.dat").write_bytes(pictures)
    (dst / "credits.txt").write_text(lines, "utf-8")
    text = (src / "MAIN/DATA/ENDSCROL.TXT").read_text("cp437").split("%")[0]
    (dst / "endscroll.txt").write_text("".join(line.rstrip() + "\n" for line in text.split("\n")), "utf-8")


main()
