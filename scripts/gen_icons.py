#!/usr/bin/env python3
"""Generate every icon from the same simple analizez mark.

Usage: python scripts/gen_icons.py
Needs Pillow:  python -m pip install pillow
"""
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
BG = (12, 20, 22)
TEAL = (45, 212, 191)
AMBER = (245, 158, 11)
WHITE = (255, 247, 230)


def rounded_mask(size: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    radius = int(size * 0.22)
    draw.rounded_rectangle([0, 0, size - 1, size - 1], radius=radius, fill=255)
    return mask


def logo(size: int) -> Image.Image:
    scale = 4
    s = size * scale
    image = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle([0, 0, s - 1, s - 1], radius=int(s * 0.22), fill=BG)

    center = s / 2
    ring = int(s * 0.28)
    stroke = max(2, int(s * 0.055))
    draw.ellipse(
        [center - ring, center - ring, center + ring, center + ring],
        outline=TEAL,
        width=stroke,
    )

    dot = int(s * 0.135)
    draw.ellipse(
        [center - dot, center - dot, center + dot, center + dot],
        fill=AMBER,
    )

    shine = int(s * 0.035)
    sx = center - dot * 0.55
    sy = center - dot * 0.55
    draw.ellipse([sx - shine, sy - shine, sx + shine, sy + shine], fill=WHITE)

    tick = int(s * 0.085)
    gap = ring + int(s * 0.035)
    width = max(2, int(s * 0.03))
    draw.line([center, center - gap - tick, center, center - gap], fill=TEAL, width=width)
    draw.line([center, center + gap, center, center + gap + tick], fill=TEAL, width=width)
    draw.line([center - gap - tick, center, center - gap, center], fill=TEAL, width=width)
    draw.line([center + gap, center, center + gap + tick, center], fill=TEAL, width=width)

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
    logo(256).save(tauri_icons / "icon.ico", sizes=[(s, s) for s in ico_sizes])

    print("icons written")


if __name__ == "__main__":
    main()
