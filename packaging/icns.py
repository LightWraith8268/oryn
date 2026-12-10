#!/usr/bin/env python3
"""Pack PNG images into a macOS `.icns`, without macOS.

`packaging/icons.sh` uses `iconutil` when it is there. It is only on macOS, so
on every other machine the icon set could not be rebuilt and the committed
`.icns` silently stayed whatever it was — which, right after a fork, means the
icon of the application this one was forked from.

A modern `.icns` is a flat container: the magic `icns`, the total length, then
one entry per image of a four-character type, its length, and a PNG. Writing
that needs no Apple tooling.

    python3 packaging/icns.py out.icns 16=a.png 32=b.png …

Sizes map to the types `iconutil` would emit for an `.iconset`. A size given
twice is an error, because the second would silently win.
"""

import struct
import sys

# Retina variants duplicate a size at twice the pixels; both types are written
# so the icon is correct on a Retina display and on one without.
TYPES_BY_PIXEL_SIZE = {
    16: [b"icp4"],
    32: [b"icp5", b"ic11"],   # 32, and 16@2x
    64: [b"ic12"],            # 32@2x
    128: [b"ic07"],
    256: [b"ic08", b"ic13"],  # 256, and 128@2x
    512: [b"ic09", b"ic14"],  # 512, and 256@2x
    1024: [b"ic10"],          # 512@2x
}


def pack(images: dict[int, bytes]) -> bytes:
    entries = []
    for pixel_size in sorted(images):
        types = TYPES_BY_PIXEL_SIZE.get(pixel_size)
        if types is None:
            raise SystemExit(f"no icns type for {pixel_size}px; expected one of {sorted(TYPES_BY_PIXEL_SIZE)}")
        png = images[pixel_size]
        if not png.startswith(b"\x89PNG\r\n\x1a\n"):
            raise SystemExit(f"{pixel_size}px image is not a PNG")
        for icon_type in types:
            entries.append(icon_type + struct.pack(">I", len(png) + 8) + png)
    body = b"".join(entries)
    return b"icns" + struct.pack(">I", len(body) + 8) + body


def main(argv: list[str]) -> None:
    if len(argv) < 3:
        raise SystemExit("usage: icns.py <out.icns> <size>=<in.png>…")
    out, images = argv[1], {}
    for pair in argv[2:]:
        size_text, _, path = pair.partition("=")
        if not path:
            raise SystemExit(f"expected <size>=<path>, got {pair!r}")
        size = int(size_text)
        if size in images:
            raise SystemExit(f"{size}px given twice")
        with open(path, "rb") as handle:
            images[size] = handle.read()
    icns = pack(images)
    with open(out, "wb") as handle:
        handle.write(icns)
    print(f"{out}: {len(images)} images, {len(icns)} bytes")


if __name__ == "__main__":
    main(sys.argv)
