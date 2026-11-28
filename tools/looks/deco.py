# Decorated rover in three layers, composed per cell:
#   paint: filled shapes at quadrant resolution (2x2 per cell), two colours
#          per cell (foreground and background);
#   lines: Braille dots (2x4 per cell), drawn in the foreground over the
#          paint, which shows as the cell's background colour;
#   parts: glyphs on top of both, also over the paint.
# Prints plain text (shapes only) and writes an ANSI true-colour version to
# deco.ansi: `cat tools/looks/deco.ansi` in a true-colour terminal.
import math, sys, os

TREAD_X0, TREAD_X1, TREAD_Y = 0.27, 0.35, 0.34
HULL_X, HULL_Y = 0.20, 0.30

COL = {
    "paint": (40, 90, 130), "stripe": (230, 170, 40), "fin": (200, 60, 50),
    "light": (255, 70, 60), "line": (190, 215, 230), "tread": (140, 150, 160),
    "part": (255, 255, 255), "antenna": (190, 215, 230), "plate": (25, 60, 90),
}

def poly_inside(pts, x, y):
    inside = False
    j = len(pts) - 1
    for i in range(len(pts)):
        xi, yi = pts[i]; xj, yj = pts[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi) + xi:
            inside = not inside
        j = i
    return inside

def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]

# Decorations: paint shapes in local metres (x right, y forward), last on top
PAINT = [
    ("paint", rect(-HULL_X, -HULL_Y, HULL_X, HULL_Y)),
    ("stripe", rect(-0.05, -HULL_Y, 0.05, HULL_Y)),
    ("fin", [(-HULL_X, -HULL_Y), (-HULL_X - 0.05, -HULL_Y - 0.12), (-HULL_X + 0.07, -HULL_Y)]),
    ("fin", [(HULL_X, -HULL_Y), (HULL_X + 0.05, -HULL_Y - 0.12), (HULL_X - 0.07, -HULL_Y)]),
    ("light", rect(-0.14, -HULL_Y - 0.03, -0.08, -HULL_Y + 0.01)),
    ("light", rect(0.08, -HULL_Y - 0.03, 0.14, -HULL_Y + 0.01)),
]
PARTS = [("barrel", 0.0, 0.33), ("eye", -0.12, 0.25), ("eye", 0.12, 0.25), ("radar", 0.0, 0.0), ("lobber", 0.0, -0.18)]
ANTENNA = (0.12, -0.15, 0.12, -0.45)  # a whip aerial, a Braille line

def tie_to_zero(v):
    f = math.floor(abs(v) + 0.5)
    if abs(abs(v) + 0.5 - f) < 1e-9:
        f -= 1
    return int(math.copysign(f, v))

QUAD = {  # bits: 1 upper left, 2 upper right, 4 lower left, 8 lower right
    0: " ", 1: "▘", 2: "▝", 3: "▀", 4: "▖", 5: "▌", 6: "▞", 7: "▛",
    8: "▗", 9: "▚", 10: "▐", 11: "▜", 12: "▄", 13: "▙", 14: "▟", 15: "█",
}

def draw(heading, cpm=16, decorate=True):
    w, h = int(cpm * 1.4) | 1, int(cpm * 0.75) | 1
    cx0, cy0 = w // 2, h // 2
    th = math.radians(heading)
    c, s = math.cos(th), math.sin(th)
    def screen(lx, ly):
        return (lx * c + ly * s) * cpm, (lx * s - ly * c) * cpm / 2
    def local(sx, sy):  # screen offset (cells, rows) back to local metres
        wx, wy = sx / cpm, sy / (cpm / 2)
        return wx * c + wy * s, wx * s - wy * c
    # paint at quadrant resolution
    paint = [[None] * (w * 2) for _ in range(h * 2)]
    if decorate:
        for py in range(h * 2):
            for px in range(w * 2):
                lx, ly = local((px + 0.5) / 2 - cx0 - 0.5, (py + 0.5) / 2 - cy0 - 0.5)
                for name, pts in PAINT:
                    if poly_inside(pts, lx, ly):
                        paint[py][px] = name
    # Braille lines
    dots = [[0] * w for _ in range(h)]
    dotcol = [[None] * w for _ in range(h)]
    def dot(lx, ly, col):
        sx, sy = screen(lx, ly)
        dx, dy = cx0 * 2 + 1 + math.floor(sx * 2), cy0 * 4 + 2 + math.floor(sy * 4)
        x, y = dx // 2, dy // 4
        if 0 <= x < w and 0 <= y < h:
            bits = ((0x01, 0x02, 0x04, 0x40), (0x08, 0x10, 0x20, 0x80))
            dots[y][x] |= bits[dx % 2][dy % 4]
            dotcol[y][x] = col
    for side in (-1, 1):  # outline treads
        x0, x1 = side * TREAD_X0, side * TREAD_X1
        n = 160
        for i in range(n + 1):
            ly = -TREAD_Y + 2 * TREAD_Y * i / n
            dot(x1, ly, "tread")
            if i in (0, n):
                for j in range(7):
                    dot(x0 + (x1 - x0) * j / 6, ly, "tread")
    n = 160
    for i in range(n + 1):  # hull outline
        t = i / n
        for (ax, ay, bx, by) in ((-HULL_X, -HULL_Y, HULL_X, -HULL_Y), (-HULL_X, HULL_Y, HULL_X, HULL_Y),
                                 (-HULL_X, -HULL_Y, -HULL_X, HULL_Y), (HULL_X, -HULL_Y, HULL_X, HULL_Y)):
            dot(ax + (bx - ax) * t, ay + (by - ay) * t, "line")
    if decorate:
        ax0, ay0, ax1, ay1 = ANTENNA
        for i in range(41):
            t = i / 40
            dot(ax0 + (ax1 - ax0) * t, ay0 + (ay1 - ay0) * t, "antenna")
    # glyph parts
    glyph = [[None] * w for _ in range(h)]
    taken = set()
    def cell(lx, ly):
        sx, sy = screen(lx, ly)
        return cx0 + tie_to_zero(sx), cy0 + tie_to_zero(sy)
    for kind, lx, ly in PARTS:
        if kind == "barrel":
            sx, sy = screen(0, 1)
            ang = math.degrees(math.atan2(sx, -sy * 2)) % 180
            near = [g for a, g in {0: "║", 26.6: "╱", 90: "═", 153.4: "╲", 180: "║"}.items() if abs(ang - a) <= 8]
            if not near:
                for k in range(25):
                    dot(lx, ly + 0.17 * k / 24, "part")
                    dot(lx + 0.012, ly + 0.17 * k / 24, "part")
                continue
            seen = []
            for k in range(13):
                p = cell(lx, ly + 0.15 * k / 12)
                if p not in seen:
                    seen.append(p)
            for (x, y) in seen:
                if 0 <= x < w and 0 <= y < h:
                    glyph[y][x] = near[0]; taken.add((x, y))
        else:
            x, y = cell(lx, ly)
            if (x, y) in taken:
                sx, sy = screen(lx, ly)
                cands = [(x + a, y + b) for a in (-1, 0, 1) for b in (-1, 0, 1) if (a, b) != (0, 0) and (x + a, y + b) not in taken]
                x, y = min(cands, key=lambda p: (p[0] - cx0 - sx) ** 2 + ((p[1] - cy0 - sy) * 2) ** 2)
            taken.add((x, y))
            glyph[y][x] = {"eye": "o", "radar": "╬", "lobber": "@"}[kind]
    # compose
    plain, ansi = [], []
    def rgb(name):
        return COL[name]
    for y in range(h):
        pr, ar = "", ""
        for x in range(w):
            q = [paint[y * 2][x * 2], paint[y * 2][x * 2 + 1], paint[y * 2 + 1][x * 2], paint[y * 2 + 1][x * 2 + 1]]
            counts = {}
            for v in q:
                if v:
                    counts[v] = counts.get(v, 0) + 1
            bg = max(counts, key=counts.get) if counts and sum(counts.values()) >= 2 else None
            if glyph[y][x]:
                ch, fg = glyph[y][x], "part"
            elif dots[y][x]:
                ch, fg = chr(0x2800 + dots[y][x]), dotcol[y][x]
            elif counts:
                # quadrant: the most common paint in the foreground, the next as background
                order = sorted(counts, key=counts.get, reverse=True)
                fg = order[0]
                bg = order[1] if len(order) > 1 else None
                bits = sum(1 << i for i, v in enumerate(q) if v == fg)
                ch = QUAD[bits]
            else:
                ch, fg, bg = " ", None, None
            pr += ch
            esc = ""
            if fg:
                esc += "\x1b[38;2;%d;%d;%dm" % rgb(fg)
            if bg:
                esc += "\x1b[48;2;%d;%d;%dm" % rgb(bg)
            ar += esc + ch + "\x1b[0m"
        plain.append(pr)
        ansi.append(ar)
    return plain, ansi

if __name__ == "__main__":
    heads = [0, 30, 45, 90, 135, 180]
    out_plain, out_ansi = [], []
    for title, deco in (("plain", False), ("decorated", True)):
        blocks = [draw(a, decorate=deco) for a in heads]
        wd = len(blocks[0][0][0]) + 2
        out_plain.append(title)
        out_ansi.append(title)
        out_plain.append("".join(f"{a}°".ljust(wd) for a in heads))
        out_ansi.append(out_plain[-1])
        for i in range(len(blocks[0][0])):
            out_plain.append("".join(b[0][i].ljust(wd) for b in blocks))
            out_ansi.append("  ".join(b[1][i] for b in blocks))
        out_plain.append("")
        out_ansi.append("")
    print("\n".join(out_plain))
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "deco.ansi"), "w") as f:
        f.write("\n".join(out_ansi) + "\n")
