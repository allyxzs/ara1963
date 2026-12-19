#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, offline, deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
TITLE = "Indian Curry Spice Notebook"
NUM = "ara1963"
SUB = "Curry bases, tempering and regional dishes"
LAYOUT = "banner"
STATS = [('400', 'onion g'), ('320', 'tomato g'), ('9.6', 'chili g'), ('35', 'minutes')]


def rgb(hexcolor):
    h = hexcolor.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


ACC = rgb("#f472b6")
ACC2 = rgb("#fbbf24")
BG = (11, 15, 23)
CARD = (22, 32, 47)
LINE = (38, 52, 76)
TEXT = (232, 237, 245)
MUTED = (159, 176, 199)
FD = "/usr/share/fonts/truetype/dejavu/"


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    try:
        return ImageFont.truetype(FD + name, size)
    except Exception:
        return ImageFont.load_default()


def motif(d, x, y, w, h, t=1.0):
    """Hero motif per layout: plate / bento grid / bowls / pan / balance."""
    cx, cy = x + w // 2, y + h // 2
    if LAYOUT == "bento":
        d.rounded_rectangle([x + 30, y + 20, x + w - 30, y + h - 20], 22, outline=ACC, width=5)
        d.rounded_rectangle([x + 48, y + 38, x + w // 2 - 8, y + h // 2], 14, fill=(18, 35, 58), outline=ACC, width=2)
        d.rounded_rectangle([x + w // 2 + 8, y + 38, x + w - 48, y + h // 2], 14, fill=(18, 35, 58), outline=(245, 158, 11), width=2)
        for i, c in enumerate([ACC, (74, 222, 128), (244, 114, 182)]):
            bx = x + 48 + i * ((w - 96) // 3)
            d.rounded_rectangle([bx, y + h // 2 + 14, bx + (w - 96) // 3 - 12, y + h - 38], 14, fill=(18, 35, 58), outline=c, width=2)
        for i in range(6):
            d.ellipse([x + 70 + (i % 3) * 44, y + 58 + (i // 3) * 40, x + 96 + (i % 3) * 44, y + 84 + (i // 3) * 40], fill=(248, 250, 252))
        d.ellipse([cx + 40, y + 58, cx + 130, y + 148], fill=(245, 158, 11))
    elif LAYOUT == "bowls":
        d.ellipse([x + 40, y + 16, x + w - 40, y + h - 16], fill=(13, 26, 18), outline=ACC, width=4)
        bowls = [(0.24, 0.42, (239, 68, 68)), (0.5, 0.34, ACC), (0.76, 0.42, (245, 158, 11)),
                 (0.36, 0.68, (248, 250, 252)), (0.64, 0.68, (56, 189, 248))]
        for fx, fy, c in bowls:
            bx, by = x + int(w * fx), y + int(h * fy)
            d.pieslice([bx - 52, by - 34, bx + 52, by + 40], 0, 180, fill=(18, 35, 58), outline=c, width=4)
            d.ellipse([bx - 40, by - 12, bx + 40, by + 4], fill=c)
    elif LAYOUT == "banner":
        r = min(h // 2 - 14, 110)
        d.ellipse([cx - 90 - r, cy - r, cx - 90 + r, cy + r], fill=(28, 16, 32), outline=ACC, width=6)
        d.ellipse([cx - 90 - r + 30, cy - r + 30, cx - 90 + r - 30, cy + r - 30], fill=(42, 20, 48), outline=(251, 191, 36), width=2)
        d.rounded_rectangle([cx - 90 + r - 6, cy - 12, cx + 190, cy + 12], 12, fill=ACC)
        for dx, dy in [(-40, -30), (0, -44), (42, -26), (-24, 22), (30, 30), (0, 0)]:
            d.ellipse([cx - 90 + dx - 9, cy + dy - 9, cx - 90 + dx + 9, cy + dy + 9], fill=(251, 191, 36))
        for dx in (-40, 0, 40):
            d.arc([cx - 90 + dx - 12, cy - r - 34, cx - 90 + dx + 12, cy - r + 6], 300, 80, fill=ACC, width=5)
    elif LAYOUT == "center":
        d.rectangle([cx - 7, y + 30, cx + 7, y + h - 50], fill=ACC)
        d.rectangle([x + 60, y + 48, x + w - 60, y + 60], fill=ACC)
        d.ellipse([cx - 16, y + 22, cx + 16, y + 54], fill=ACC2)
        for bx, c in [(x + 110, ACC), (x + w - 110, ACC2)]:
            d.line([bx, y + 60, bx - 44, y + 140], fill=(196, 181, 253), width=3)
            d.line([bx, y + 60, bx + 44, y + 140], fill=(196, 181, 253), width=3)
            d.pieslice([bx - 58, y + 118, bx + 58, y + 196], 0, 180, fill=(20, 29, 45), outline=c, width=5)
        d.polygon([(cx - 34, y + h - 26), (cx + 34, y + h - 26), (cx, y + h - 66)], fill=ACC2)
    else:  # split: olive plate
        r = min(h // 2 - 12, 118)
        d.ellipse([cx - 60 - r, cy - r, cx - 60 + r, cy + r], fill=(20, 29, 45), outline=ACC, width=6)
        d.ellipse([cx - 60 - r + 34, cy - r + 34, cx - 60 + r - 34, cy + r - 34], outline=ACC, width=2)
        d.line([cx - 130, cy + 62, cx + 6, cy - 66], fill=(132, 204, 22), width=6)
        for i in range(4):
            lx, ly = cx - 104 + i * 34, cy + 38 - i * 32
            d.ellipse([lx - 22, ly - 9, lx + 22, ly + 9], fill=(132, 204, 22))
            d.ellipse([lx + 6, ly + 12, lx + 30, ly + 36], fill=(63, 98, 18), outline=(163, 230, 53), width=2)
        d.ellipse([cx + 96, cy - 88, cx + 176, cy - 8], outline=ACC, width=5)
        d.polygon([(cx + 136, cy - 76), (cx + 152, cy - 44), (cx + 136, cy - 22), (cx + 120, cy - 44)], fill=ACC)
        d.rounded_rectangle([cx + 84, cy + 26, cx + 196, cy + 44], 9, fill=ACC)
        d.rounded_rectangle([cx + 100, cy + 58, cx + 180, cy + 76], 9, fill=(132, 204, 22))


def frame(width, height, reveal=1.0):
    img = Image.new("RGB", (width, height), BG)
    d = ImageDraw.Draw(img)
    s = width / 1280.0
    d.ellipse([width * 0.62, -height * 0.55, width * 1.25, height * 0.35], fill=tuple(int(c * 0.22) for c in ACC))
    d.text((48 * s, 36 * s), NUM, font=font(int(44 * s), True), fill=ACC)
    tw = d.textlength(NUM + " ", font=font(int(44 * s), True))
    d.text((48 * s + tw, 36 * s), TITLE, font=font(int(40 * s), True), fill=TEXT)
    d.text((50 * s, 96 * s), SUB, font=font(int(21 * s)), fill=MUTED)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        bx = width - (300 - i * 84) * s
        d.rounded_rectangle([bx, 40 * s, bx + 72 * s, 86 * s], int(23 * s),
                            fill=ACC if i == 0 else CARD, outline=LINE, width=2)
        d.text((bx + 20 * s, 50 * s), lab, font=font(int(22 * s), True),
               fill=BG if i == 0 else MUTED)
    d.rounded_rectangle([48 * s, 150 * s, width - 48 * s, 470 * s], int(26 * s), fill=CARD, outline=LINE, width=2)
    motif(d, int(90 * s), int(168 * s), int(width - 180 * s), int(284 * s))
    n = len(STATS)
    shown = max(1, int(round(n * reveal)))
    cw = (width - 96 * s - (n - 1) * 18 * s) / n
    for i, (val, lab) in enumerate(STATS[:shown]):
        bx = 48 * s + i * (cw + 18 * s)
        d.rounded_rectangle([bx, 500 * s, bx + cw, 640 * s], int(22 * s), fill=(13, 20, 32), outline=LINE, width=2)
        d.text((bx + 24 * s, 528 * s), val, font=font(int(46 * s), True), fill=ACC)
        d.text((bx + 24 * s, 592 * s), lab.upper(), font=font(int(18 * s), True), fill=MUTED)
    d.rounded_rectangle([48 * s, 676 * s, width - 48 * s, 692 * s], int(8 * s), fill=(28, 38, 56))
    d.rounded_rectangle([48 * s, 676 * s, 48 * s + (width - 96 * s) * reveal, 692 * s], int(8 * s), fill=ACC)
    d.text((50 * s, 716 * s), "Local and private - 127.0.0.1 only - zero dependencies",
           font=font(int(19 * s)), fill=MUTED)
    return img


def main():
    assets = os.path.join(ROOT, "assets")
    os.makedirs(assets, exist_ok=True)
    frame(1280, 800, 1.0).save(os.path.join(assets, "print.png"))
    frames = [frame(800, 500, (i + 1) / 16) for i in range(16)]
    frames[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets written: print.png demo.gif")


if __name__ == "__main__":
    main()
