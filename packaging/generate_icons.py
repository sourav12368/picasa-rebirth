#!/usr/bin/env python3
"""Build every platform icon from the SVG masters in packaging/logo/.

    python generate_icons.py [repo-root]

Outputs: windows/picasa-rebirth.ico, macos/AppIcon.icns (+ AppIcon.iconset for
`iconutil`), linux/picasa-rebirth.png (512) and linux/picasa-rebirth.svg.

PNGs are rasterised with resvg (or rsvg-convert / inkscape) when one is on PATH.
Otherwise the committed PNGs in packaging/logo/png/ are used, so the installers
work on machines with no renderer. Only the Python standard library is needed.
"""
import os
import shutil
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
LOGO = os.path.join(HERE, "logo")
PNG_DIR = os.path.join(LOGO, "png")
SVG = {
    "appicon": os.path.join(LOGO, "picasa-rebirth-appicon.svg"),  # squircle plate + mark (64 px and up)
    "appicon-small": os.path.join(LOGO, "picasa-rebirth-appicon-small.svg"),  # plate + small mark (macOS 16/32)
    "mark": os.path.join(LOGO, "picasa-rebirth-mark.svg"),  # bare flower, transparent
    "mark-small": os.path.join(LOGO, "picasa-rebirth-mark-small.svg"),  # bare flower, open aperture (16-48 px)
}
SIZES = {
    "appicon": (64, 128, 256, 512, 1024),
    "appicon-small": (16, 32),
    "mark": (16, 32, 64, 128, 256, 512, 1024),
    "mark-small": (16, 24, 32, 48),
}
BARE_MAX = 48  # Windows .ico: at or below this size use the squircle-less small mark


def png_path(kind, size):
    return os.path.join(PNG_DIR, f"{kind}-{size}.png")


def find_renderer():
    cargo_bin = os.path.join(os.path.expanduser("~"), ".cargo", "bin")
    for exe in ("resvg", "rsvg-convert", "inkscape"):
        found = shutil.which(exe) or shutil.which(exe, path=cargo_bin)
        if found:
            return exe, found
    return None, None


def rasterise(kind, exe, svg, size, out):
    if kind == "resvg":
        cmd = [exe, "-w", str(size), svg, out]
    elif kind == "rsvg-convert":
        cmd = [exe, "-w", str(size), "-h", str(size), "-o", out, svg]
    else:
        cmd = [exe, "-w", str(size), "-h", str(size), "-o", out, svg]
    subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def ensure_pngs():
    os.makedirs(PNG_DIR, exist_ok=True)
    kind, exe = find_renderer()
    if kind:
        for name, sizes in SIZES.items():
            for s in sizes:
                rasterise(kind, exe, SVG[name], s, png_path(name, s))
        print(f"rasterised with {kind}")
    else:
        print("no SVG renderer found; using committed PNGs in packaging/logo/png")
    missing = [png_path(n, s) for n, ss in SIZES.items() for s in ss if not os.path.exists(png_path(n, s))]
    if missing:
        sys.exit("missing icon PNGs (install resvg: cargo install resvg): " + ", ".join(missing))


def read(path):
    with open(path, "rb") as f:
        return f.read()


def ico_png(size):
    """Windows: bare flower on transparent at every size (small variant up to 48 px)."""
    return read(png_path("mark-small" if size <= BARE_MAX else "mark", size))


def mac_png(size):
    """macOS: squircle always (small-mark plate for 16/32, full plate from 64 up)."""
    return read(png_path("appicon-small" if size <= 32 else "appicon", size))


def write_ico(path):
    sizes = [16, 24, 32, 48, 64, 128, 256]
    blobs = [ico_png(s) for s in sizes]
    out = bytearray(struct.pack("<HHH", 0, 1, len(sizes)))
    offset = 6 + 16 * len(sizes)
    for s, blob in zip(sizes, blobs):
        dim = 0 if s >= 256 else s
        out += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
    for blob in blobs:
        out += blob
    with open(path, "wb") as f:
        f.write(out)


# (iconset file name, pixel size, icns type code)
MAC = [
    ("icon_16x16.png", 16, b"icp4"),
    ("icon_16x16@2x.png", 32, b"ic11"),
    ("icon_32x32.png", 32, b"icp5"),
    ("icon_32x32@2x.png", 64, b"ic12"),
    ("icon_128x128.png", 128, b"ic07"),
    ("icon_128x128@2x.png", 256, b"ic13"),
    ("icon_256x256.png", 256, b"ic08"),
    ("icon_256x256@2x.png", 512, b"ic14"),
    ("icon_512x512.png", 512, b"ic09"),
    ("icon_512x512@2x.png", 1024, b"ic10"),
]


def write_icns(path):
    body = b"".join(code + struct.pack(">I", 8 + len(mac_png(s))) + mac_png(s) for _, s, code in MAC)
    with open(path, "wb") as f:
        f.write(b"icns" + struct.pack(">I", 8 + len(body)) + body)


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(HERE)
    pkg = os.path.join(root, "packaging")
    ensure_pngs()

    iconset = os.path.join(pkg, "macos", "AppIcon.iconset")
    os.makedirs(iconset, exist_ok=True)
    for name, size, _ in MAC:
        with open(os.path.join(iconset, name), "wb") as f:
            f.write(mac_png(size))
    write_icns(os.path.join(pkg, "macos", "AppIcon.icns"))

    os.makedirs(os.path.join(pkg, "windows"), exist_ok=True)
    write_ico(os.path.join(pkg, "windows", "picasa-rebirth.ico"))

    os.makedirs(os.path.join(pkg, "linux"), exist_ok=True)
    shutil.copyfile(png_path("appicon", 512), os.path.join(pkg, "linux", "picasa-rebirth.png"))
    shutil.copyfile(SVG["appicon"], os.path.join(pkg, "linux", "picasa-rebirth.svg"))
    for size in SIZES["mark-small"]:
        d = os.path.join(pkg, "linux", "hicolor", f"{size}x{size}", "apps")
        os.makedirs(d, exist_ok=True)
        shutil.copyfile(png_path("mark-small", size), os.path.join(d, "picasa-rebirth.png"))
    print("icons written")


if __name__ == "__main__":
    main()
