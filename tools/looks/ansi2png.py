# Render an ANSI true-colour text file to a PNG the way a terminal would:
# Braille and block characters drawn as shapes (as most terminals do
# themselves), everything else from DejaVu Sans Mono.
# python3 ansi2png.py in.ansi out.png
import re, sys
from PIL import Image, ImageDraw, ImageFont

CW, CH = 10, 20
FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 16)
BG = (12, 14, 20)

def parse(path):
    rows = []
    for line in open(path, encoding="utf-8").read().split("\n"):
        cells, fg, bg = [], (220, 220, 220), None
        i = 0
        while i < len(line):
            m = re.match(r"\x1b\[([0-9;]*)m", line[i:])
            if m:
                p = [int(x) for x in m.group(1).split(";") if x]
                if not p or p == [0]:
                    fg, bg = (220, 220, 220), None
                k = 0
                while k < len(p):
                    if p[k] == 38 and p[k + 1] == 2:
                        fg = tuple(p[k + 2:k + 5]); k += 5
                    elif p[k] == 48 and p[k + 1] == 2:
                        bg = tuple(p[k + 2:k + 5]); k += 5
                    else:
                        k += 1
                i += len(m.group(0))
                continue
            cells.append((line[i], fg, bg))
            i += 1
        rows.append(cells)
    return rows

def draw_cell(d, x, y, ch, fg, bg):
    x0, y0 = x * CW, y * CH
    if bg:
        d.rectangle([x0, y0, x0 + CW - 1, y0 + CH - 1], fill=bg)
    o = ord(ch)
    if 0x2800 <= o <= 0x28FF:
        bits = o - 0x2800
        pos = [(0, 0, 0x01), (0, 1, 0x02), (0, 2, 0x04), (1, 0, 0x08), (1, 1, 0x10), (1, 2, 0x20), (0, 3, 0x40), (1, 3, 0x80)]
        for cx, cy, b in pos:
            if bits & b:
                px, py = x0 + 2 + cx * 5, y0 + 2 + cy * 5
                d.ellipse([px, py, px + 2.5, py + 2.5], fill=fg)
        return
    quads = {"▘": 1, "▝": 2, "▀": 3, "▖": 4, "▌": 5, "▞": 6, "▛": 7, "▗": 8, "▚": 9, "▐": 10, "▜": 11, "▄": 12, "▙": 13, "▟": 14, "█": 15}
    if ch in quads:
        q = quads[ch]
        hw, hh = CW // 2, CH // 2
        for i, (qx, qy) in enumerate(((0, 0), (1, 0), (0, 1), (1, 1))):
            if q & (1 << i):
                d.rectangle([x0 + qx * hw, y0 + qy * hh, x0 + qx * hw + hw - 1, y0 + qy * hh + hh - 1], fill=fg)
        return
    if ch != " ":
        d.text((x0, y0 + 1), ch, font=FONT, fill=fg)

def main(src, dst, scale=2):
    rows = parse(src)
    w = max(len(r) for r in rows)
    img = Image.new("RGB", (w * CW, len(rows) * CH), BG)
    d = ImageDraw.Draw(img)
    for y, r in enumerate(rows):
        for x, (ch, fg, bg) in enumerate(r):
            draw_cell(d, x, y, ch, fg, bg)
    img = img.resize((img.width * scale // 2, img.height * scale // 2), Image.LANCZOS)
    img.save(dst)

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
