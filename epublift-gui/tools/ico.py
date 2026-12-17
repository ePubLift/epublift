#!/usr/bin/env python3
"""Join square PNGs into one Windows .ico (each kept as PNG inside, which
Windows reads since Vista):
    python3 -I epublift-gui/tools/ico.py out.ico 16.png 32.png … 256.png
"""
import pathlib, struct, sys

out, *files = sys.argv[1:]
pngs = [pathlib.Path(f).read_bytes() for f in files]
head, body = struct.pack("<HHH", 0, 1, len(pngs)), b""
for data in pngs:
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG"
    w, h = struct.unpack(">II", data[16:24])
    assert w == h <= 256, "icons are square, at most 256 px"
    head += struct.pack("<BBBBHHII", w % 256, h % 256, 0, 0, 1, 32, len(data),
                        6 + 16 * len(pngs) + len(body))
    body += data
pathlib.Path(out).write_bytes(head + body)
