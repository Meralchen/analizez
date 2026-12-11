#!/usr/bin/env python3
"""Build the German analizez handbook from handbuch.md.

Run from the repository root:
    /tmp/hbvenv/bin/python docs/handbuch/build_handbuch.py

The Markdown subset is deliberately small: headings, paragraphs, bullet lists,
bold/code spans and images. That keeps text and PDF in one place.
"""
from __future__ import annotations

import html
import re
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import cm
from reportlab.platypus import (
    BaseDocTemplate,
    Frame,
    Image,
    KeepTogether,
    ListFlowable,
    ListItem,
    PageBreak,
    PageTemplate,
    Paragraph,
    Spacer,
)
from reportlab.lib.utils import ImageReader

HERE = Path(__file__).resolve().parent
IMG = HERE / "img"
SOURCE = HERE / "handbuch.md"
OUT = HERE / "analizez-handbuch.pdf"
VERSION = "0.r2"

INK = colors.HexColor("#1E2A25")
MUTED = colors.HexColor("#5D6B63")
GREEN = colors.HexColor("#0C6B4F")
ACCENT = colors.HexColor("#10A36F")
CREAM = colors.HexColor("#F5F1E7")
LINE = colors.HexColor("#D9D4C6")

styles = getSampleStyleSheet()
body = ParagraphStyle(
    "body", parent=styles["BodyText"], fontName="Helvetica", fontSize=9.2,
    leading=12.4, textColor=INK, spaceAfter=5,
)
lead = ParagraphStyle("lead", parent=body, fontSize=11.6, leading=14.6, textColor=GREEN)
h1 = ParagraphStyle(
    "h1", parent=styles["Title"], fontName="Helvetica-Bold", fontSize=26,
    leading=30, textColor=INK, alignment=TA_LEFT, spaceAfter=6,
)
h2 = ParagraphStyle(
    "h2", parent=styles["Heading2"], fontName="Helvetica-Bold", fontSize=14,
    leading=17, textColor=GREEN, spaceBefore=10, spaceAfter=6,
)
h3 = ParagraphStyle(
    "h3", parent=styles["Heading3"], fontName="Helvetica-Bold", fontSize=10.4,
    leading=13, textColor=INK, spaceBefore=7, spaceAfter=3,
)
caption = ParagraphStyle(
    "caption", parent=body, fontSize=7.4, leading=9.4, textColor=MUTED, spaceBefore=2,
)
small = ParagraphStyle("small", parent=body, fontSize=7.6, leading=10, textColor=MUTED)


def inline(text: str) -> str:
    text = html.escape(text)
    text = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", text)
    text = re.sub(r"`(.+?)`", r'<font name="Courier">\1</font>', text)
    return text


def para(text: str, style=body) -> Paragraph:
    return Paragraph(inline(text), style)


def picture(name: str, width_cm: float = 16.2) -> Image:
    path = IMG / Path(name).name
    if not path.exists():
        raise FileNotFoundError(f"Screenshot fehlt: {path}")
    w, h = ImageReader(str(path)).getSize()
    width = width_cm * cm
    return Image(str(path), width=width, height=width * h / w)


def image_block(name: str, text: str):
    return KeepTogether([picture(name), para(text, caption)])


def bullets(items: list[str]):
    return ListFlowable(
        [ListItem(para(item), leftIndent=12, value="•") for item in items],
        bulletType="bullet",
        start="•",
        leftIndent=14,
        bulletFontSize=8,
        spaceAfter=5,
    )


def header_footer(canvas, doc):
    canvas.saveState()
    canvas.setFillColor(GREEN)
    canvas.rect(0, A4[1] - 9, A4[0], 9, stroke=0, fill=1)
    canvas.setFont("Helvetica", 7)
    canvas.setFillColor(MUTED)
    canvas.drawString(42, 24, f"analizez · Handbuch · Alpha v{VERSION}")
    canvas.drawRightString(A4[0] - 42, 24, f"Seite {doc.page}")
    logo = IMG / "logo-on-light.png"
    if logo.exists():
        canvas.drawImage(str(logo), A4[0] - 76, 18, width=9, height=9, mask="auto")
    canvas.setStrokeColor(LINE)
    canvas.setLineWidth(0.5)
    canvas.line(42, 34, A4[0] - 42, 34)
    canvas.restoreState()


def parse(markdown: str):
    story = []
    lines = markdown.splitlines()
    index = 0
    first = True
    page_break_before = {"2.", "4.", "6.", "8."}
    while index < len(lines):
        line = lines[index].rstrip()
        if not line:
            index += 1
            continue
        if line.startswith("# "):
            if first:
                story += [
                    picture("logo-on-light.png", 2.6),
                    Spacer(1, 2),
                    para(f"analizez · ALPHA v{VERSION}", small),
                    para(line[2:], h1),
                    para("Von der Mikroskopaufnahme bis zur Zahl", lead),
                    Spacer(1, 6),
                ]
                first = False
            else:
                story.append(para(line[2:], h1))
            index += 1
            continue
        if line.startswith("## "):
            title = line[3:]
            number = title.split(" ", 1)[0]
            if number in page_break_before:
                story.append(PageBreak())
            story.append(para(title, h2))
            index += 1
            continue
        if line.startswith("### "):
            story.append(para(line[4:], h3))
            index += 1
            continue
        match = re.match(r"!\[(.*?)\]\((.*?)\)", line)
        if match:
            story.append(image_block(match.group(2), match.group(1)))
            story.append(Spacer(1, 5))
            index += 1
            continue
        if line.startswith("- "):
            items = []
            while index < len(lines) and lines[index].startswith("- "):
                items.append(lines[index][2:].strip())
                index += 1
            story.append(bullets(items))
            continue
        block = [line.strip()]
        index += 1
        while index < len(lines):
            nxt = lines[index].strip()
            if not nxt or nxt.startswith(("#", "!", "- ")):
                break
            block.append(nxt)
            index += 1
        story.append(para(" ".join(block)))
    return story


def build():
    markdown = SOURCE.read_text(encoding="utf-8")
    doc = BaseDocTemplate(
        str(OUT),
        pagesize=A4,
        leftMargin=42,
        rightMargin=42,
        topMargin=56,
        bottomMargin=42,
        title=f"analizez – Handbuch (Alpha v{VERSION})",
        author="analizez",
        subject="Arbeitsablauf für die Mikroskop-Auswertung",
    )
    frame = Frame(42, 42, A4[0] - 84, A4[1] - 98, id="main", showBoundary=0)
    doc.addPageTemplates([PageTemplate(id="page", frames=[frame], onPage=header_footer)])
    doc.build(parse(markdown))
    print(OUT)


if __name__ == "__main__":
    build()
