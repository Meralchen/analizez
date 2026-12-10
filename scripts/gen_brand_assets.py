#!/usr/bin/env python3
"""Build every brand asset from the two supplied logo SVGs.

The SVGs stay unchanged. The raster files use the same geometry and colours:
the 'a' magnifier and the green dot. The program icon gets a dark square tile so
the white glyph is visible on light and dark Windows surfaces.

Needs Pillow:  /tmp/hbvenv/bin/python scripts/gen_brand_assets.py
"""
import io
import struct
from pathlib import Path
from shutil import copyfile

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
WEB = ROOT / "web"
NATIVE = ROOT / "native" / "app" / "assets"
TAURI = ROOT / "src-tauri" / "icons"
HANDBUCH = ROOT / "docs" / "handbuch" / "img"

DARK = (18, 21, 24)       # #121518
WHITE = (255, 255, 255)
GREEN = (20, 184, 133)    # #14b885


def glyph(size: int, color: tuple[int, int, int], tile: tuple[int, int, int] | None = None) -> Image.Image:
    """Draw the supplied SVG geometry at `size` with 4x supersampling."""
    ss = 4
    s = size * ss
    scale = s / 512.0
    mask = Image.new("L", (s, s), 0)
    draw = ImageDraw.Draw(mask)
    cx, cy = 205.0 * scale, 250.0 * scale

    def ellipse(radius: float, fill: int) -> None:
        r = radius * scale
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=fill)

    def line(width: float, fill: int) -> None:
        end = (381.89 * scale, 426.89 * scale)
        half = width * scale / 2.0
        draw.line((cx, cy, *end), fill=fill, width=int(round(width * scale)))
        for x, y in ((cx, cy), end):
            draw.ellipse((x - half, y - half, x + half, y + half), fill=fill)

    ellipse(186.44, 255)
    rect = (
        330.44 * scale,
        63.56 * scale,
        (330.44 + 61.0) * scale,
        (63.56 + 306.8) * scale,
    )
    draw.rectangle(rect, fill=255)
    ellipse(127.44, 0)
    line(62.54, 0)
    ellipse(98.53, 255)
    line(34.22, 255)
    ellipse(69.62, 0)

    image = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    image.paste((*color, 255), (0, 0, s, s), mask)
    dot = 40.71 * scale
    dx, dy = 472.86 * scale, 397.03 * scale
    draw_dot = ImageDraw.Draw(image)
    draw_dot.ellipse((dx - dot, dy - dot, dx + dot, dy + dot), fill=(*GREEN, 255))
    if tile is not None:
        base = Image.new("RGBA", (s, s), (*tile, 255))
        base.alpha_composite(image)
        # Rounded tile, so the icon does not look like a hard black box in the
        # taskbar. The glyph and the green dot stay fully opaque.
        tile_mask = Image.new("L", (s, s), 0)
        ImageDraw.Draw(tile_mask).rounded_rectangle(
            [0, 0, s - 1, s - 1], radius=int(s * 0.20), fill=255
        )
        base.putalpha(tile_mask)
        image = base
    out = image.resize((size, size), Image.LANCZOS)
    if tile is not None:
        # Keep a true transparent corner even after downsampling to 16 px.
        for corner in ((0, 0), (size - 1, 0), (0, size - 1), (size - 1, size - 1)):
            out.putpixel(corner, (0, 0, 0, 0))
    return out


def save_png(image: Image.Image, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path)
    print(f"{path.relative_to(ROOT)} {image.width}x{image.height}")


def write_ico(path: Path, images: list[Image.Image]) -> None:
    """Write a real ICO with one PNG payload per size, including 512.

    The ICO directory has one byte for width/height. 0 means 256 in the
    classic format; we still write the 512 payload with 0 so the file holds
    every requested size and tools can read the PNG header.
    """
    payloads = []
    for image in images:
        buffer = io.BytesIO()
        image.save(buffer, format="PNG")
        payloads.append(buffer.getvalue())
    header = struct.pack("<HHH", 0, 1, len(images))
    entries = b""
    offset = 6 + 16 * len(images)
    for image, payload in zip(images, payloads):
        side = image.width
        byte = 0 if side >= 256 else side
        entries += struct.pack(
            "<BBBBHHII", byte, byte, 0, 0, 1, 32, len(payload), offset
        )
        offset += len(payload)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(header + entries + b"".join(payloads))


def main() -> None:
    # The file names describe the ink, not the surface. Use by contrast:
    # dark ink on a light surface, white ink on a dark surface.
    copyfile(WEB / "logo-white-version-hd.svg", WEB / "logo-light.svg")
    copyfile(WEB / "logo-black-version-hd.svg", WEB / "logo-dark.svg")
    copyfile(WEB / "logo-white-version-hd.svg", WEB / "logo.svg")

    for name, ink in (("logo-on-light.png", DARK), ("logo-on-dark.png", WHITE)):
        save_png(glyph(512, ink), NATIVE / name)
        save_png(glyph(512, ink), HANDBUCH / name)

    # Program icons: dark tile, white glyph, green dot.
    for size in (192, 512):
        save_png(glyph(size, WHITE, DARK), WEB / "icons" / f"icon-{size}.png")
    for size in (32, 128, 256, 512):
        name = {32: "32x32.png", 128: "128x128.png", 256: "128x128@2x.png", 512: "icon.png"}[size]
        save_png(glyph(size, WHITE, DARK), TAURI / name)

    icons = []
    for size in (16, 24, 32, 48, 64, 128, 256, 512):
        icon = glyph(size, WHITE, DARK)
        icons.append(icon)
        save_png(icon, NATIVE / f"icon-{size}.png")
    write_ico(NATIVE / "icon.ico", icons)
    write_ico(TAURI / "icon.ico", icons)
    print("native/app/assets/icon.ico 16,24,32,48,64,128,256,512")

    # Quick sanity checks on the visible colours.
    light = Image.open(NATIVE / "logo-on-light.png").convert("RGBA")
    assert light.getpixel((0, 0))[3] == 0, "logo must have a transparent corner"
    colours = light.getcolors(maxcolors=1_000_000) or []
    assert any(alpha == 255 and (r, g, b) == DARK for _, (r, g, b, alpha) in colours)
    assert any((r, g, b, alpha) == (*GREEN, 255) for _, (r, g, b, alpha) in colours)


if __name__ == "__main__":
    main()
