#!/usr/bin/env python3
"""Generate assets/icon.png — the plugin icon for Beautiful MCP.

A simple original mark: a bracket opening onto three connected nodes
(the tool catalog a Code Mode agent discovers one node at a time).

Stdlib only (zlib + struct). Run from the repo root:

    python3 assets/icon.py
"""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

SIZE = 512
BG = (14, 36, 30)        # deep green-black field
INK = (216, 240, 232)    # glyph strokes
ACCENT = (46, 204, 160)  # node fill


def image() -> list[list[tuple[int, int, int]]]:
    px = [[BG for _ in range(SIZE)] for _ in range(SIZE)]

    def stroke(x: int, y: int, color=INK, width: int = 14) -> None:
        half = width // 2
        for dx in range(-half, half + 1):
            for dy in range(-half, half + 1):
                a, b = x + dx, y + dy
                if 0 <= a < SIZE and 0 <= b < SIZE:
                    px[b][a] = color

    def line(x0: int, y0: int, x1: int, y1: int, color=INK, width: int = 14) -> None:
        steps = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(steps + 1):
            x = round(x0 + (x1 - x0) * i / steps)
            y = round(y0 + (y1 - y0) * i / steps)
            stroke(x, y, color, width)

    def node(cx: int, cy: int, radius: int = 44) -> None:
        for y in range(cy - radius, cy + radius + 1):
            for x in range(cx - radius, cx + radius + 1):
                if 0 <= x < SIZE and 0 <= y < SIZE and (x - cx) ** 2 + (y - cy) ** 2 <= radius**2:
                    px[y][x] = ACCENT
        # ink ring
        for y in range(cy - radius - 9, cy + radius + 10):
            for x in range(cx - radius - 9, cx + radius + 10):
                d2 = (x - cx) ** 2 + (y - cy) ** 2
                if (radius + 9) ** 2 >= d2 > radius**2 and 0 <= x < SIZE and 0 <= y < SIZE:
                    px[y][x] = INK

    # The bracket: a left square bracket, mid height, opening right.
    bx = 128
    line(bx, 96, bx, 416, width=18)          # spine
    line(bx, 96, bx + 64, 96, width=18)      # top arm
    line(bx, 416, bx + 64, 416, width=18)    # bottom arm

    # Three nodes fanning out of the bracket's mouth.
    node(312, 128)
    node(312, 256)
    node(312, 384)
    # Connectors from the bracket's mouth to each node.
    line(196, 256, 262, 128, width=10)
    line(196, 256, 262, 256, width=10)
    line(196, 256, 262, 384, width=10)
    return px


def write_png(path: Path, px) -> None:
    raw = bytearray()
    for row in px:
        raw.append(0)  # filter: none
        for r, g, b in row:
            raw.extend((r, g, b))

    def chunk(kind: bytes, data: bytes) -> bytes:
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    ihdr = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 2, 0, 0, 0)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )


if __name__ == "__main__":
    out = Path(__file__).resolve().parent / "icon.png"
    write_png(out, image())
    print("wrote %s (%dx%d)" % (out, SIZE, SIZE))
