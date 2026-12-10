#!/usr/bin/env python3
"""Check the generated logo files: sizes, transparency and brand colours."""
from __future__ import annotations

import hashlib
import struct
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
NATIVE = ROOT / "native" / "app" / "assets"
WEB = ROOT / "web"
TAURI = ROOT / "src-tauri" / "icons"
GREEN = (0x14, 0xB8, 0x85)
DARK = (0x12, 0x15, 0x18)
WHITE = (0xFF, 0xFF, 0xFF)
BLACK_SHA = "4d1591f7c923c99c56c6c40ce01df689e0550b77e7c3664d623a8ef8ddbff013"
WHITE_SHA = "00cd69b0828f73b2085cffa24e672cd8ba23bce20da37096f48645d6b4388255"
ICON_SIZES = (16, 24, 32, 48, 64, 128, 256, 512)
problems: list[str] = []


def check_png(path: Path, size: int) -> None:
    if not path.exists():
        problems.append(f"missing {path.relative_to(ROOT)}")
        return
    with Image.open(path) as image:
        image = image.convert("RGBA")
        if image.size != (size, size):
            problems.append(f"{path.relative_to(ROOT)} is {image.size}, expected {size}x{size}")
        alpha = image.getchannel("A")
        if alpha.getextrema() != (0, 255):
            problems.append(f"{path.relative_to(ROOT)} has no transparent pixels")
        # The green dot is fully inside the glyph at 512 and 256.
        if size >= 256:
            pixel = image.getpixel((int(size * 472.86 / 512), int(size * 397.03 / 512)))
            if pixel[:3] != GREEN:
                problems.append(f"{path.relative_to(ROOT)} green dot is {pixel[:3]}, expected {GREEN}")


def check_ico(path: Path) -> None:
    if not path.exists():
        problems.append(f"missing {path.relative_to(ROOT)}")
        return
    data = path.read_bytes()
    if len(data) < 6:
        problems.append(f"{path.relative_to(ROOT)} is too small")
        return
    reserved, kind, count = struct.unpack("<HHH", data[:6])
    if (reserved, kind, count) != (0, 1, len(ICON_SIZES)):
        problems.append(f"{path.relative_to(ROOT)} header is {(reserved, kind, count)}")
        return
    offset = 6 + 16 * count
    for index in range(count):
        entry = data[6 + 16 * index : 6 + 16 * (index + 1)]
        width, height, _, _, _, _, length, data_offset = struct.unpack("<BBBBHHII", entry)
        if data_offset != offset or length == 0:
            problems.append(f"{path.relative_to(ROOT)} entry {index} has a bad offset")
        offset += length
        expected = ICON_SIZES[index]
        expected_byte = expected if expected < 256 else 0
        if (width, height) != (expected_byte, expected_byte):
            problems.append(f"{path.relative_to(ROOT)} entry {index} is {width}x{height}")
        if expected >= 256:
            payload = data[data_offset : data_offset + length]
            if payload[:8] != b"\x89PNG\r\n\x1a\n":
                problems.append(f"{path.relative_to(ROOT)} entry {index} is not PNG")
            elif struct.unpack(">II", payload[16:24]) != (expected, expected):
                problems.append(f"{path.relative_to(ROOT)} entry {index} PNG size is wrong")


for size in ICON_SIZES:
    check_png(NATIVE / f"icon-{size}.png", size)
check_png(NATIVE / "logo-on-light.png", 512)
check_png(NATIVE / "logo-on-dark.png", 512)
check_ico(NATIVE / "icon.ico")
check_png(WEB / "icons" / "icon-192.png", 192)
check_png(WEB / "icons" / "icon-512.png", 512)
check_png(TAURI / "32x32.png", 32)
check_png(TAURI / "128x128.png", 128)
check_png(TAURI / "128x128@2x.png", 256)
check_png(TAURI / "icon.png", 512)
check_ico(TAURI / "icon.ico")

for path, expected in (
    (ROOT / "docs" / "brand" / "logo-black-version-hd.svg", BLACK_SHA),
    (ROOT / "docs" / "brand" / "logo-white-version-hd.svg", WHITE_SHA),
    (WEB / "logo-dark.svg", BLACK_SHA),
    (WEB / "logo-light.svg", WHITE_SHA),
    (WEB / "logo.svg", WHITE_SHA),
):
    if not path.exists():
        problems.append(f"missing {path.relative_to(ROOT)}")
        continue
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if digest != expected:
        problems.append(f"{path.relative_to(ROOT)} differs from the approved SVG")

for name, expected in (("logo-on-light.png", DARK), ("logo-on-dark.png", WHITE)):
    path = NATIVE / name
    if path.exists():
        with Image.open(path) as image:
            pixel = image.convert("RGBA").getpixel((205, 90))
        if pixel[:3] != expected or pixel[3] != 255:
            problems.append(f"{path.relative_to(ROOT)} glyph is {pixel}, expected {expected}")

if problems:
    for problem in problems:
        print("FAIL", problem)
    raise SystemExit(1)
print("logo check passed")
