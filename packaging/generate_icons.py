#!/usr/bin/env python3
"""Generate matching Picasa Rebirth logos (flipped right, opposite RGB colors) for macOS, Windows, and Linux."""
import math
import os
import struct
import sys
import zlib

# Classic Picasa petal colors inverted (255 - R, 255 - G, 255 - B):
PETAL_COLORS = [
    (21, 188, 202),   # Opposite of Red (234, 67, 53)
    (4, 67, 250),     # Opposite of Yellow (251, 188, 5)
    (203, 87, 172),   # Opposite of Green (52, 168, 83)
    (113, 219, 85),   # Opposite of Purple (142, 36, 170)
    (189, 122, 11),   # Opposite of Blue (66, 133, 244)
]


def point_in_poly(x, y, poly):
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        xi, yi = poly[i]
        xj, yj = poly[j]
        if ((yi > y) != (yj > y)) and (x < (xj - xi) * (y - yi) / ((yj - yi) or 1e-12) + xi):
            inside = not inside
        j = i
    return inside


def build_petals(size):
    cx = size * 0.5
    cy = size * 0.5
    radius = size * 0.35
    r_in = radius * 0.34
    gap = max(1.2, radius * 0.08)
    step = math.tau / 5.0
    base_angle = -math.pi * 0.5
    petals = []
    for i in range(5):
        a0 = base_angle + i * step
        a1 = base_angle + (i + 1) * step
        # Flipped horizontally to the right (x -> -x)
        p0x, p0y = -r_in * math.cos(a0), r_in * math.sin(a0)
        p1x, p1y = -r_in * math.cos(a1), r_in * math.sin(a1)
        ex, ey = p1x - p0x, p1y - p0y
        elen = math.hypot(ex, ey) or 1.0
        ex /= elen
        ey /= elen
        rx, ry = -math.cos(a0), math.sin(a0)
        am = 0.5 * (a0 + a1)
        nx, ny = -math.cos(am), math.sin(am)
        nlen = math.hypot(nx, ny) or 1.0
        sx, sy = (nx / nlen) * gap, (ny / nlen) * gap

        q0 = (cx + p0x + ex * (gap * 0.45) + sx, cy + p0y + ey * (gap * 0.45) + sy)
        q1 = (cx + p0x + ex * (radius * 0.74) + sx, cy + p0y + ey * (radius * 0.74) + sy)
        q2 = (cx - radius * math.cos(a0 + step * 0.62) + sx, cy + radius * math.sin(a0 + step * 0.62) + sy)
        q3 = (cx + p0x + rx * (radius - r_in) + sx, cy + p0y + ry * (radius - r_in) + sy)
        petals.append(([q0, q1, q2, q3], PETAL_COLORS[i]))
    return petals


def render_png_bytes(size):
    w = h = size
    pad = max(1.0, size * 0.07)
    rad = max(3.0, size * 0.22)
    petals = build_petals(size)
    ss = 3 if size <= 256 else 2
    inv_ss2 = 1.0 / (ss * ss)
    offsets = [(sx + 0.5) / ss for sx in range(ss)]

    def in_round_rect(x, y):
        x0, y0, x1, y1 = pad, pad, w - pad, h - pad
        if x < x0 or x >= x1 or y < y0 or y >= y1:
            return False
        cx = max(x0 + rad, min(x, x1 - rad - 1))
        cy = max(y0 + rad, min(y, y1 - rad - 1))
        return (x - cx) ** 2 + (y - cy) ** 2 <= rad * rad

    rows = []
    for y in range(h):
        row = bytearray([0])
        t_y = y / float(2 * size)
        for x in range(w):
            r_acc = g_acc = b_acc = a_acc = 0.0
            bg_r = 18 + 14 * (x / float(2 * size) + t_y)
            bg_g = 20 + 16 * (x / float(2 * size) + t_y)
            bg_b = 26 + 24 * (x / float(2 * size) + t_y)
            for oy in offsets:
                py = y + oy
                for ox in offsets:
                    px = x + ox
                    if not in_round_rect(px, py):
                        continue
                    a_acc += 255.0
                    hit = None
                    for poly, col in petals:
                        if point_in_poly(px, py, poly):
                            hit = col
                            break
                    if hit is not None:
                        r_acc += hit[0]
                        g_acc += hit[1]
                        b_acc += hit[2]
                    else:
                        r_acc += bg_r
                        g_acc += bg_g
                        b_acc += bg_b
            a_val = int(round(a_acc * inv_ss2))
            if a_val == 0:
                row.extend((0, 0, 0, 0))
            else:
                alpha_f = a_acc / 255.0
                row.extend((
                    int(round(r_acc / alpha_f)),
                    int(round(g_acc / alpha_f)),
                    int(round(b_acc / alpha_f)),
                    a_val,
                ))
        rows.append(bytes(row))

    raw = b"".join(rows)

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b"")


def write_svg(path):
    size = 128
    petals = build_petals(size)
    polys = []
    for poly, (r, g, b) in petals:
        pts = " ".join(f"{x:.2f},{y:.2f}" for x, y in poly)
        polys.append(f'  <polygon points="{pts}" fill="#{r:02x}{g:02x}{b:02x}" stroke="#101216" stroke-width="1.5"/>')
    svg = (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">\n'
        '  <rect x="9" y="9" width="110" height="110" rx="28" fill="#161922" stroke="#3e414b" stroke-width="2"/>\n'
        + "\n".join(polys)
        + "\n</svg>\n"
    )
    with open(path, "w", encoding="utf-8") as f:
        f.write(svg)


def write_ico(path):
    sizes = [16, 32, 48, 256]
    pngs = [render_png_bytes(s) for s in sizes]
    header = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6 + 16 * len(sizes)
    entries = []
    for s, data in zip(sizes, pngs):
        dim = 0 if s >= 256 else s
        entries.append(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset))
        offset += len(data)
    with open(path, "wb") as f:
        f.write(header)
        for e in entries:
            f.write(e)
        for data in pngs:
            f.write(data)


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.getcwd()
    iconset = os.path.join(root, "packaging", "macos", "AppIcon.iconset")
    os.makedirs(iconset, exist_ok=True)
    os.makedirs(os.path.join(root, "packaging", "linux"), exist_ok=True)
    os.makedirs(os.path.join(root, "packaging", "windows"), exist_ok=True)

    specs = [
        ("icon_16x16.png", 16),
        ("icon_16x16@2x.png", 32),
        ("icon_32x32.png", 32),
        ("icon_32x32@2x.png", 64),
        ("icon_128x128.png", 128),
        ("icon_128x128@2x.png", 256),
        ("icon_256x256.png", 256),
        ("icon_256x256@2x.png", 512),
        ("icon_512x512.png", 512),
        ("icon_512x512@2x.png", 1024),
    ]
    cache = {}
    for fname, sz in specs:
        if sz not in cache:
            cache[sz] = render_png_bytes(sz)
        with open(os.path.join(iconset, fname), "wb") as f:
            f.write(cache[sz])

    with open(os.path.join(root, "packaging", "linux", "picasa-rebirth.png"), "wb") as f:
        f.write(cache[256])
    write_svg(os.path.join(root, "packaging", "linux", "picasa-rebirth.svg"))
    write_ico(os.path.join(root, "packaging", "windows", "picasa-rebirth.ico"))


if __name__ == "__main__":
    main()
