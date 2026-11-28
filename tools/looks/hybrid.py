# Hybrid rover drawing with true proportions: the rover has real size in
# metres, drawn at CPM cells per metre across and CPM/2 down (cells are
# about twice as tall as wide). Near the four main headings treads and hull
# are box glyphs; in between they are Braille, which draws any angle.
# Parts are glyphs on top at every angle.
import math, sys

CPM = 12
SNAP = 15  # degrees from a main heading still drawn in glyphs

# local metres: x right, y forward. A 0.7 m square footprint (the sim's disc).
TREAD_X0, TREAD_X1, TREAD_Y = 0.27, 0.35, 0.34
HULL_X, HULL_Y = 0.20, 0.30

TRACKS = {
    # style: (N/S left, N/S right, E/W top, E/W bottom, rolling frames or None)
    "tank":   ("╟", "╢", "╤", "╧", ("╠", "╣", "╦", "╩")),
    "rail":   ("║", "║", "═", "═", ("╫", "╫", "╪", "╪")),
    "bracket": ("[", "]", "▄", "▀", None),
}

class Canvas:
    def __init__(s, w, h):
        s.w, s.h = w, h
        s.ch = [[None] * w for _ in range(h)]
        s.dots = [[0] * w for _ in range(h)]
    def glyph(s, cx, cy, c):
        if 0 <= cx < s.w and 0 <= cy < s.h:
            s.ch[cy][cx] = c
    def dot(s, x, y):  # x, y in cells
        dx, dy = math.floor(x * 2), math.floor(y * 4)
        cx, cy = dx // 2, dy // 4
        if 0 <= cx < s.w and 0 <= cy < s.h:
            bits = ((0x01, 0x02, 0x04, 0x40), (0x08, 0x10, 0x20, 0x80))
            s.dots[cy][cx] |= bits[dx % 2][dy % 4]
    def rows(s):
        out = []
        for y in range(s.h):
            r = ""
            for x in range(s.w):
                c = s.ch[y][x]
                r += c if c else (chr(0x2800 + s.dots[y][x]) if s.dots[y][x] else " ")
            out.append(r)
        return out

def draw(heading, parts, style="tank", roll=0):
    w, h = int(CPM * 1.2) | 1, int(CPM * 0.6) | 1
    cv = Canvas(w, h)
    ox, oy = w / 2, h / 2
    off = heading % 90
    off = min(off, 90 - off)
    main = off <= SNAP
    shape_h = round(heading / 90) * 90 if main else heading
    th = math.radians(shape_h)
    c, s = math.cos(th), math.sin(th)
    def to_cell(lx, ly):
        wx, wy = lx * c + ly * s, lx * s - ly * c
        return ox + wx * CPM, oy + wy * CPM / 2
    def to_local(x, y):  # cell coords (centre) back to local metres
        wx, wy = (x - ox) / CPM, (y - oy) / (CPM / 2)
        return wx * c + wy * s, wx * s - wy * c
    off = heading % 90
    off = min(off, 90 - off)
    main = off <= SNAP
    k = round(heading / 90) % 4  # 0 N, 1 E, 2 S, 3 W when main
    L, R, T, B, roll_set = TRACKS[style]
    if main:
        # sample every cell centre: tread, hull edge, or nothing
        hull = set()
        for y in range(h):
            for x in range(w):
                lx, ly = to_local(x + 0.5, y + 0.5)
                if abs(ly) <= TREAD_Y and TREAD_X0 <= abs(lx) <= TREAD_X1:
                    left = lx < 0
                    alt = roll_set and (x + y + roll) % 2
                    if k in (0, 2):
                        g = (roll_set[0] if left else roll_set[1]) if alt else (L if left else R)
                        if k == 2:
                            g = {L: R, R: L}.get(g, g) if not alt else {roll_set[0]: roll_set[1], roll_set[1]: roll_set[0]}.get(g, g)
                    else:
                        top = (left and k == 1) or (not left and k == 3)
                        g = (roll_set[2] if top else roll_set[3]) if alt else (T if top else B)
                    cv.glyph(x, y, g)
                elif abs(lx) <= HULL_X and abs(ly) <= HULL_Y:
                    hull.add((x, y))
        box = {(0, 1, 1, 0): "┌", (0, 1, 0, 1): "┐", (1, 0, 1, 0): "└", (1, 0, 0, 1): "┘"}
        for (x, y) in hull:
            n, so, e, wv = (x, y - 1) in hull, (x, y + 1) in hull, (x + 1, y) in hull, (x - 1, y) in hull
            if n and so and e and wv:
                continue
            if not (n and so):
                g = box.get((int(n), int(so), int(e), int(wv)), "─")
            else:
                g = "│"
            cv.glyph(x, y, g)
    else:
        # Braille treads with cross ticks, and the hull outline
        for side in (-1, 1):
            x0, x1 = side * TREAD_X0, side * TREAD_X1
            n = 60
            for i in range(n + 1):
                ly = -TREAD_Y + 2 * TREAD_Y * i / n
                cv.dot(*to_cell((x0 + x1) / 2, ly))
                if (i + roll * 5) % 10 == 0:  # tread ticks
                    for j in range(5):
                        cv.dot(*to_cell(x0 - side * 0.02 + (x1 - x0 + side * 0.04) * j / 4, ly))
        n = 80
        for i in range(n + 1):
            t = i / n
            for (ax, ay, bx, by) in ((-HULL_X, -HULL_Y, HULL_X, -HULL_Y), (-HULL_X, HULL_Y, HULL_X, HULL_Y),
                                     (-HULL_X, -HULL_Y, -HULL_X, HULL_Y), (HULL_X, -HULL_Y, HULL_X, HULL_Y)):
                cv.dot(*to_cell(ax + (bx - ax) * t, ay + (by - ay) * t))
    # parts: glyphs on top at every angle
    a8 = round((heading % 360) / 45) % 8
    for p in parts:
        kind, lx, ly = p
        if kind == "barrel":
            g = "║╱═╲║╱═╲"[a8]
            for d in (0.0, 0.1):
                x, y = to_cell(lx, ly + d)
                cv.glyph(math.floor(x), math.floor(y), g)
        else:
            x, y = to_cell(lx, ly)
            cv.glyph(math.floor(x), math.floor(y), {"eye": "o", "radar": "╬", "lobber": "@"}[kind])
    return cv.rows()

def sheet(title, parts, heads, style):
    print(f"{title}  [{style}]")
    blocks = [draw(a, parts, style) for a in heads]
    wd = len(blocks[0][0]) + 1
    print("".join(f"{a}°".ljust(wd) for a in heads))
    for i in range(len(blocks[0])):
        print("".join(b[i].ljust(wd) for b in blocks))
    print()

gunner = [("barrel", 0.0, 0.33), ("eye", -0.12, 0.25), ("eye", 0.12, 0.25), ("radar", 0.0, 0.0), ("lobber", 0.0, -0.18)]
heads = [0, 10, 25, 45, 65, 90, 135, 180, 225, 270]
for style in ("tank", "rail", "bracket"):
    sheet("gunner", gunner, heads, style)
print("rolling (tank, 0° and 45°, two frames)")
fr = [draw(0, gunner, "tank", 0), draw(0, gunner, "tank", 1), draw(45, gunner, "tank", 0), draw(45, gunner, "tank", 1)]
for i in range(len(fr[0])):
    print("".join(b[i].ljust(16) for b in fr))
