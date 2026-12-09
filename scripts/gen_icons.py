#!/usr/bin/env python3
"""Generate every icon from the analizez a. mark.

Usage: python scripts/gen_icons.py
Needs Pillow:  python -m pip install pillow
"""
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
BG = (20, 20, 22)
MARK = (212, 212, 216)
GREEN = (16, 185, 129)


def rounded_mask(size: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    draw.rounded_rectangle([0, 0, size - 1, size - 1], radius=int(size * 0.20), fill=255)
    return mask


def logo(size: int) -> Image.Image:
    scale = 4
    s = size * scale
    image = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle([0, 0, s - 1, s - 1], radius=int(s * 0.20), fill=BG)

    unit = s / 128
    draw.ellipse(
        [(49 - 27) * unit, (62 - 27) * unit, (49 + 27) * unit, (62 + 27) * unit],
        fill=MARK,
    )
    draw.rectangle([70 * unit, 35 * unit, 87 * unit, 89 * unit], fill=MARK)
    draw.ellipse(
        [(49 - 11) * unit, (62 - 11) * unit, (49 + 11) * unit, (62 + 11) * unit],
        fill=BG,
    )
    draw.ellipse(
        [(103 - 10) * unit, (80 - 10) * unit, (103 + 10) * unit, (80 + 10) * unit],
        fill=GREEN,
    )

    image = image.resize((size, size), Image.LANCZOS)
    image.putalpha(rounded_mask(size))
    return image


def main() -> None:
    web_icons = ROOT / "web" / "icons"
    tauri_icons = ROOT / "src-tauri" / "icons"
    web_icons.mkdir(parents=True, exist_ok=True)
    tauri_icons.mkdir(parents=True, exist_ok=True)

    for size, name in [(192, "icon-192.png"), (512, "icon-512.png")]:
        logo(size).save(web_icons / name)

    for size, name in [
        (32, "32x32.png"),
        (128, "128x128.png"),
        (256, "128x128@2x.png"),
        (512, "icon.png"),
    ]:
        logo(size).save(tauri_icons / name)

    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    logo(256).save(tauri_icons / "icon.ico", sizes=[(size, size) for size in ico_sizes])

    print("icons written")


if __name__ == "__main__":
    main()
