#!/usr/bin/env python3
"""Generate the Picasa Rebirth logo SVGs (mark, small mark, app icons) from one petal.

    python packaging/logo/build_logo.py

Geometry is one teardrop petal rotated by exact multiples of 72 degrees about the
true centre (0,0). Overlaps are not blended at render time: the lens where petal k
meets petal k+1 is drawn explicitly with a precomputed screen-style tint, so every
SVG renderer gives the same clean, luminous result. Stdlib only.
"""
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))

# name: (hex, ) in swirl order. Hex values are OKLCH-balanced (see docs/development/LOGO.md).
COLOURS = ["#1EC6D6", "#4C85FF", "#E263BC", "#76DB58", "#FFB21F"]

# Full mark: petals overlap slightly (lens tint). Small mark: open aperture, no overlap.
FULL = dict(R=160, cr=255, ca=-84, tr=62, ta=-118, fil=22)
SMALL = dict(R=140, cr=250, ca=-84, tr=108, ta=-118, fil=34, lens=False)


def pol(r, a):
    a = math.radians(a)
    return r * math.cos(a), r * math.sin(a)


def petal_path(R, cr, ca, tr, ta, fil, **_):
    """Teardrop: lobe circle (centre cr@ca, radius R) with tangents to a filleted tip at tr@ta."""
    cx, cy = pol(cr, ca)
    tx, ty = pol(tr, ta)
    d = math.hypot(cx - tx, cy - ty)
    base = math.atan2(cy - ty, cx - tx)
    half = math.asin(R / d)  # half-angle of the tangent cone at the tip
    # tangent points on the lobe circle
    tl = math.sqrt(d * d - R * R)
    pts = []
    for s in (+1, -1):
        ang = base + s * half
        pts.append((tx + tl * math.cos(ang), ty + tl * math.sin(ang), ang))
    # fillet at the tip: circle radius fil tangent to both lines
    back = fil / math.tan(half)  # distance from tip along each line to fillet tangent point
    f = [(tx + back * math.cos(p[2]), ty + back * math.sin(p[2])) for p in pts]
    (p1x, p1y, _a), (p2x, p2y, _b) = pts
    # sweep so the big arc runs the long way round the lobe
    return (
        f"M{f[0][0]:.2f},{f[0][1]:.2f}L{p1x:.2f},{p1y:.2f}"
        f"A{R},{R} 0 1 0 {p2x:.2f},{p2y:.2f}"
        f"L{f[1][0]:.2f},{f[1][1]:.2f}"
        f"A{fil},{fil} 0 0 0 {f[0][0]:.2f},{f[0][1]:.2f}Z"
    )


def _lin(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def _oklab_l(rgb):
    r, g, b = (_lin(c) for c in rgb)
    l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b) ** (1 / 3)
    m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b) ** (1 / 3)
    s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b) ** (1 / 3)
    return 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s


def mix_glass(a, b):
    """Overlap tint: half average, half screen blend, then guaranteed lighter than both petals."""
    ca = [int(a[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    cb = [int(b[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    out = [0.25 * (x + y) / 2 + 0.75 * (1 - (1 - x) * (1 - y)) for x, y in zip(ca, cb)]
    floor = max(_oklab_l(ca), _oklab_l(cb)) + 0.04
    t = 0.0
    while _oklab_l([x + (1 - x) * t for x in out]) < floor and t < 1:
        t += 0.02
    out = [x + (1 - x) * t for x in out]
    return "#%02X%02X%02X" % tuple(round(v * 255) for v in out)


def mark_group(p, scale=1.0, tx=0.0, ty=0.0, lens=None):
    """SVG <g> with the five petals (+ lenses). Centre is the group's origin."""
    lens = p.get("lens", True) if lens is None else lens
    d = petal_path(**p)
    out = [f'<g transform="translate({tx:g} {ty:g}) scale({scale:g})">']
    out.append("<defs>")
    out.append(f'<path id="petal" d="{d}"/>')
    out.append('<clipPath id="cp"><use href="#petal"/></clipPath>')
    out.append("</defs>")
    for k, c in enumerate(COLOURS):
        out.append(f'<use href="#petal" fill="{c}" transform="rotate({72 * k})"/>')
    if lens:
        # lens where petal k is overlapped by petal k+1 (and k+1's lobe over k): clip k+1 to k
        for k, c in enumerate(COLOURS):
            nxt = COLOURS[(k + 1) % 5]
            out.append(
                f'<g transform="rotate({72 * k})"><g clip-path="url(#cp)">'
                f'<use href="#petal" fill="{mix_glass(c, nxt)}" transform="rotate(72)"/></g></g>'
            )
    out.append("</g>")
    return "\n".join(out)


def mark_svg(p, fit_radius, size=1024, margin=0):
    # scale so the farthest point of the mark from the centre sits at (size/2 - margin)
    s = (size / 2 - margin) / fit_radius
    c = size / 2
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" width="{size}" height="{size}">\n'
        "  <title>Picasa Rebirth</title>\n"
        f"{mark_group(p, s, c, c)}\n</svg>\n"
    )


def far_radius(p, n=3600):
    """Max distance from the origin to the petal outline (analytic via sampling the lobe circle)."""
    cx, cy = pol(p["cr"], p["ca"])
    return math.hypot(cx, cy) + p["R"]


def plate_path(cx=512, cy=512, half=412, n=7, steps=160):
    pts = []
    for i in range(steps):
        t = 2 * math.pi * i / steps
        c, s = math.cos(t), math.sin(t)
        x = cx + half * math.copysign(abs(c) ** (2 / n), c)
        y = cy + half * math.copysign(abs(s) ** (2 / n), s)
        pts.append(f"{x:.1f},{y:.1f}")
    return "M" + "L".join(pts) + "Z"


def appicon_svg(p, fit_radius, mark_scale):
    s = mark_scale / fit_radius * 412 / 1.0  # mark_scale = fraction of plate half-width reached by the farthest petal point
    body = plate_path()
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <title>Picasa Rebirth</title>
  <defs>
    <path id="body" d="{body}"/>
    <linearGradient id="face" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#EEF0F4"/></linearGradient>
    <linearGradient id="sheen" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.9"/><stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0"/></linearGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="0.4" stop-color="#000000" stop-opacity="0.06"/><stop offset="1" stop-color="#000000" stop-opacity="0.16"/></linearGradient>
    <filter id="shadow" x="-15%" y="-15%" width="130%" height="140%" color-interpolation-filters="sRGB">
      <feDropShadow dx="0" dy="12" stdDeviation="16" flood-color="#0B1020" flood-opacity="0.22"/>
      <feDropShadow dx="0" dy="2" stdDeviation="3" flood-color="#0B1020" flood-opacity="0.18"/>
    </filter>
  </defs>
  <use href="#body" fill="url(#face)" filter="url(#shadow)"/>
  <use href="#body" fill="url(#sheen)"/>
  <use href="#body" fill="none" stroke="url(#rim)" stroke-width="2"/>
{mark_group(p, s, 512, 512)}
</svg>
'''


def write(name, text):
    with open(os.path.join(HERE, name), "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def main():
    fr, fs = far_radius(FULL), far_radius(SMALL)
    write("picasa-rebirth-mark.svg", mark_svg(FULL, fr, margin=40))
    write("picasa-rebirth-mark-small.svg", mark_svg(SMALL, fs, margin=24))
    write("picasa-rebirth-appicon.svg", appicon_svg(FULL, fr, 0.70))
    write("picasa-rebirth-appicon-small.svg", appicon_svg(SMALL, fs, 0.80))
    print("far radius", fr, fs)


if __name__ == "__main__":
    main()
