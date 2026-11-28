# Arena drawing: Braille treads and hull at every angle, with the parts as
# glyphs embedded in the Braille. Rounding is symmetric around the rover's
# centre cell (so 180 degrees is a true half turn of 0), and part glyphs
# that want the same cell spread out to the nearest free one.
import math

TREAD_X0, TREAD_X1, TREAD_Y = 0.27, 0.35, 0.34
HULL_X, HULL_Y = 0.20, 0.30

def tie_to_zero(v):
    """Round to the nearest whole number, ties toward zero (symmetric)."""
    f = math.floor(abs(v) + 0.5)
    if abs(abs(v) + 0.5 - f) < 1e-9:  # exactly half: toward zero
        f -= 1
    return int(math.copysign(f, v))

class Canvas:
    def __init__(s, w, h):
        s.w, s.h = w, h
        s.ch = [[None] * w for _ in range(h)]
        s.dots = [[0] * w for _ in range(h)]
    def glyph(s, x, y, c):
        if 0 <= x < s.w and 0 <= y < s.h:
            s.ch[y][x] = c
    def dot(s, dx, dy):  # dot coordinates
        cx, cy = dx // 2, dy // 4
        if 0 <= cx < s.w and 0 <= cy < s.h:
            bits = ((0x01, 0x02, 0x04, 0x40), (0x08, 0x10, 0x20, 0x80))
            s.dots[cy][cx] |= bits[dx % 2][dy % 4]
    def rows(s):
        return ["".join(s.ch[y][x] or (chr(0x2800 + s.dots[y][x]) if s.dots[y][x] else " ") for x in range(s.w)) for y in range(s.h)]

def draw(heading, parts, cpm, roll=0, tread='ticks'):
    w = int(cpm * 1.3) | 1
    h = int(cpm * 0.65) | 1
    cv = Canvas(w, h)
    cx0, cy0 = w // 2, h // 2
    th = math.radians(heading)
    c, s = math.cos(th), math.sin(th)
    def screen(lx, ly):  # offset from the rover centre in cells (x) and rows (y)
        wx, wy = lx * c + ly * s, lx * s - ly * c
        return wx * cpm, wy * cpm / 2
    def cell(lx, ly):
        x, y = screen(lx, ly)
        return cx0 + tie_to_zero(x), cy0 + tie_to_zero(y)
    def dot(lx, ly):
        x, y = screen(lx, ly)
        # dots: 2 across and 4 down per cell; the centre cell's middle is the origin
        cv.dot(cx0 * 2 + 1 + math.floor(x * 2), cy0 * 4 + 2 + math.floor(y * 4))
    # treads: a centre line and cross ticks that roll
    for side in (-1, 1):
        x0, x1 = side * TREAD_X0, side * TREAD_X1
        n = 160
        for i in range(n + 1):
            ly = -TREAD_Y + 2 * TREAD_Y * i / n
            if tread == "ticks":
                dot((x0 + x1) / 2, ly)
                if (i + roll * 6) % 16 == 0:
                    for j in range(7):
                        dot(x0 - side * 0.02 + (x1 - x0 + side * 0.04) * j / 6, ly)
            elif tread == "rails":
                dot(x0, ly); dot(x1, ly)
            elif tread == "ladder":
                dot(x0, ly); dot(x1, ly)
                if (i + roll * 8) % 32 == 0:
                    for j in range(7):
                        dot(x0 + (x1 - x0) * j / 6, ly)
            elif tread == "links":
                if ((i + roll * 4) // 8) % 2 == 0:
                    dot((x0 + x1) / 2, ly)
            elif tread == "track":
                # outer edge with moving notches (it rolls), inner edge solid, closed ends
                if ((i + roll * 4) // 6) % 4 != 0:
                    dot(x1, ly)
                dot(x0, ly)
                if i in (0, n):
                    for j in range(7):
                        dot(x0 + (x1 - x0) * j / 6, ly)
            elif tread == "outline":
                dot(x1, ly)
                if i in (0, n):
                    for j in range(7):
                        dot(x0 + (x1 - x0) * j / 6, ly)
    # hull outline
    n = 160
    for i in range(n + 1):
        t = i / n
        for (ax, ay, bx, by) in ((-HULL_X, -HULL_Y, HULL_X, -HULL_Y), (-HULL_X, HULL_Y, HULL_X, HULL_Y),
                                 (-HULL_X, -HULL_Y, -HULL_X, HULL_Y), (HULL_X, -HULL_Y, HULL_X, HULL_Y)):
            dot(ax + (bx - ax) * t, ay + (by - ay) * t)
    # parts: glyphs, spread out where two want one cell
    taken = set()
    def place(lx, ly, g):
        x, y = cell(lx, ly)
        if (x, y) in taken:
            sx, sy = screen(lx, ly)
            # try neighbours, nearest to the true position first
            cands = [(x + dx, y + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1) if (dx, dy) != (0, 0)]
            cands = [p for p in cands if p not in taken]
            if not cands:
                return
            x, y = min(cands, key=lambda p: (p[0] - cx0 - sx) ** 2 + ((p[1] - cy0 - sy) * 2) ** 2)
        taken.add((x, y))
        cv.glyph(x, y, g)
    a8 = round((heading % 360) / 45) % 8
    for kind, lx, ly in parts:
        if kind == "barrel":
            # screen angle of the barrel, 0 = up, measured on screen (cells are 1:2)
            sx, sy = screen(0, 1)
            ang = math.degrees(math.atan2(sx, -sy * 2)) % 180  # sy in rows; a row is 2 widths tall
            glyphs = {0: "║", 26.6: "╱", 90: "═", 153.4: "╲", 180: "║"}
            near = [g for a, g in glyphs.items() if abs(ang - a) <= 8]
            if not near:
                for k in range(25):
                    dot(lx, ly + 0.17 * k / 24)
                    dot(lx + 0.012, ly + 0.17 * k / 24)
                continue
            g = near[0]
            seen = []
            for k in range(13):
                p = cell(lx, ly + 0.15 * k / 12)
                if p not in seen:
                    seen.append(p)
            for (x, y) in seen:
                taken.add((x, y))
                cv.glyph(x, y, g)
        else:
            place(lx, ly, {"eye": "o", "radar": "╬", "lobber": "@"}[kind])
    return cv.rows()

def sheet(parts, cpm, heads):
    blocks = [draw(a, parts, cpm) for a in heads]
    wd = len(blocks[0][0]) + 2
    print(f"{cpm} cells per metre ({cpm / 4:g}x today): rover {round(cpm * 0.7)} cells across, {round(cpm * 0.35)} rows down")
    print("".join(f"{a}°".ljust(wd) for a in heads))
    for i in range(len(blocks[0])):
        print("".join(b[i].ljust(wd) for b in blocks))
    print()

if __name__ == "__main__":
    gunner = [("barrel", 0.0, 0.33), ("eye", -0.12, 0.25), ("eye", 0.12, 0.25), ("radar", 0.0, 0.0), ("lobber", 0.0, -0.18)]
    import sys
    styles = sys.argv[1:] or ["ticks", "rails", "ladder", "links", "outline"]
    for t in styles:
        print("treads:", t)
        hs = [0, 20, 30, 45, 60, 90, 135, 180]
        blocks = [draw(a, gunner, 16, tread=t) for a in hs]
        wd = len(blocks[0][0]) + 1
        print("".join(f"{a}°".ljust(wd) for a in hs))
        for i in range(len(blocks[0])):
            print("".join(b[i].ljust(wd) for b in blocks))
        print()
