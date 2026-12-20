#!/usr/bin/env python3
"""Compose packaging/logo/png/preview.png from the rendered PNGs (needs Pillow)."""
import os
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
P = os.path.join(HERE, "png")


def ld(n):
    return Image.open(os.path.join(P, n)).convert("RGBA")


W, H = 1800, 1000
LIGHT, DARK = (246, 247, 250), (28, 29, 33)
im = Image.new("RGB", (W, H), LIGHT)
d = ImageDraw.Draw(im)
d.rectangle([900, 0, W, H], fill=DARK)


def put(src, x, y, size=None, bg=None, nearest=False):
    if size:
        src = src.resize((size, size), Image.NEAREST if nearest else Image.LANCZOS)
    im.paste(src, (x, y), src)


def label(x, y, t, dark):
    d.text((x, y), t, fill=(200, 200, 205) if dark else (90, 92, 100))


for half, dark in ((0, False), (900, True)):
    x0 = half + 40
    label(x0, 16, "Mark and app icon, %s background" % ("dark" if dark else "light"), dark)
    put(ld("mark-1024.png"), x0, 40, 380)
    put(ld("appicon-1024.png"), x0 + 400, 40, 380)
    # sizes row: bare mark
    label(x0, 450, "Bare mark 16 24 32 48 (small variant, exact pixels) then 64 128 256", dark)
    x = x0
    for s in (16, 24, 32, 48):
        put(ld(f"mark-small-{s}.png"), x, 480)
        x += s + 24
    for s in (64, 128, 256):
        put(ld(f"mark-{s}.png"), x, 480, s)
        x += s + 24
    # zoomed 16 and 32 (nearest x8 / x4)
    label(x0, 770, "16 px x8 | 32 px x4 (nearest)", dark)
    put(ld("mark-small-16.png"), x0, 790, 128, nearest=True)
    put(ld("mark-small-32.png"), x0 + 160, 790, 128, nearest=True)
    label(x0 + 320, 770, "App icon 64 128 256", dark)
    x = x0 + 320
    for s in (64, 128, 256):
        put(ld(f"appicon-{s}.png"), x, 790 if s < 256 else 725, s)
        x += s + 16
    label(x0 + 320, 700, "icns 16/32 plate", dark)
    put(ld("appicon-small-16.png"), x0 + 440, 696)
    put(ld("appicon-small-32.png"), x0 + 470, 690)
im.save(os.path.join(P, "preview.png"))
print("preview written")
