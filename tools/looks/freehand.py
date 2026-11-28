# Free-hand glyph art drawn facing north, rotated by turning each glyph into
# a bitmap, rotating the bitmap, and matching glyphs back (chafa-style).
import math

CW, CH = 4, 8  # sub-pixels per cell

def bm(fn):
    return tuple(tuple(1 if fn(x, y) else 0 for x in range(CW)) for y in range(CH))

def line_bm(x0, y0, x1, y1, thick=0.6):
    def f(x, y):
        px, py = x + 0.5, y + 0.5
        dx, dy = x1 - x0, y1 - y0
        L = dx * dx + dy * dy
        t = max(0, min(1, ((px - x0) * dx + (py - y0) * dy) / L)) if L else 0
        qx, qy = x0 + t * dx, y0 + t * dy
        return (px - qx) ** 2 + ((py - qy) / 2) ** 2 <= thick
    return f

def union(*fs):
    return lambda x, y: any(f(x, y) for f in fs)

V = line_bm(2, 0, 2, 8)
H = line_bm(0, 4, 4, 4, 0.3)
U = line_bm(2, 0, 2, 4); D = line_bm(2, 4, 2, 8)
L = line_bm(0, 4, 2, 4, 0.3); R = line_bm(2, 4, 4, 4, 0.3)
GLYPHS = {
    " ": bm(lambda x, y: False),
    "│": bm(V), "─": bm(H),
    "╱": bm(line_bm(4, 0, 0, 8)), "╲": bm(line_bm(0, 0, 4, 8)),
    "┼": bm(union(V, H)), "╳": bm(union(line_bm(4, 0, 0, 8), line_bm(0, 0, 4, 8))),
    "┌": bm(union(D, R)), "┐": bm(union(D, L)), "└": bm(union(U, R)), "┘": bm(union(U, L)),
    "├": bm(union(V, R)), "┤": bm(union(V, L)), "┬": bm(union(H, D)), "┴": bm(union(H, U)),
    "╵": bm(U), "╷": bm(D), "╴": bm(L), "╶": bm(R),
    "█": bm(lambda x, y: True),
    "▀": bm(lambda x, y: y < 4), "▄": bm(lambda x, y: y >= 4),
    "▌": bm(lambda x, y: x < 2), "▐": bm(lambda x, y: x >= 2),
    "▘": bm(lambda x, y: x < 2 and y < 4), "▝": bm(lambda x, y: x >= 2 and y < 4),
    "▖": bm(lambda x, y: x < 2 and y >= 4), "▗": bm(lambda x, y: x >= 2 and y >= 4),
    "o": bm(lambda x, y: 1.0 <= math.hypot(x - 1.5, (y - 4.5) / 2) <= 1.9),
    "·": bm(lambda x, y: x in (1, 2) and y == 4),
    "[": bm(lambda x, y: (x == 1 and 1 <= y <= 6) or (x == 2 and y in (1, 6))),
    "]": bm(lambda x, y: (x == 2 and 1 <= y <= 6) or (x == 1 and y in (1, 6))),
}

def to_bitmap(art):
    h, w = len(art), max(len(r) for r in art)
    img = [[0] * (w * CW) for _ in range(h * CH)]
    for cy, row in enumerate(art):
        for cx, ch in enumerate(row.ljust(w)):
            g = GLYPHS.get(ch, GLYPHS["█"] if ch != " " else GLYPHS[" "])
            for y in range(CH):
                for x in range(CW):
                    img[cy * CH + y][cx * CW + x] = g[y][x]
    return img, w, h

def rotate(img, w, h, deg, out_w, out_h):
    th = math.radians(deg)
    # sub-pixels are 1 wide and 1 tall on screen in a 4x8 cell (cells are 1:2)
    iw, ih = w * CW, h * CH
    ow, oh = out_w * CW, out_h * CH
    out = [[0] * ow for _ in range(oh)]
    for y in range(oh):
        for x in range(ow):
            # screen units: one sub-pixel is 1 across, 1 down (4x8 cell ~ 1:2)
            dx, dy = x + 0.5 - ow / 2, y + 0.5 - oh / 2
            sx = dx * math.cos(th) + dy * math.sin(th) + iw / 2
            sy = -dx * math.sin(th) + dy * math.cos(th) + ih / 2
            if 0 <= sx < iw and 0 <= sy < ih:
                out[y][x] = img[int(sy)][int(sx)]
    return out

def to_glyphs(img, w, h):
    rows = []
    for cy in range(h):
        r = ""
        for cx in range(w):
            cell = tuple(tuple(img[cy * CH + y][cx * CW + x] for x in range(CW)) for y in range(CH))
            best = min(GLYPHS, key=lambda g: sum(a != b for ra, rb in zip(GLYPHS[g], cell) for a, b in zip(ra, rb)))
            r += best
        rows.append(r)
    return rows

ART = [
    "   │   ",
    "[┌─┼─┐]",
    "[│ o │]",
    "[└───┘]",
]
img, w, h = to_bitmap(ART)
ow, oh = 9, 6
heads = [0, 20, 45, 90, 135, 180]
blocks = [to_glyphs(rotate(img, w, h, a, ow, oh), ow, oh) for a in heads]
print("free-hand art (drawn once, facing north), turned by bitmap and glyph matching")
print("".join(f"{a}°".ljust(ow + 3) for a in heads))
for i in range(oh):
    print("".join(b[i].ljust(ow + 3) for b in blocks))
