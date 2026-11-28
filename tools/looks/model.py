# Prototype: a rover as a model of parts, drawn at any heading with glyphs
# picked by each part's angle, plus Braille for fine and round things.
import math, sys

def line_glyph(ang, kind):
    """Glyph for a line running at world angle ang (0 = up the screen)."""
    # angle on screen, folded to 0..180, in steps of 45
    k = round(((math.degrees(ang) % 180) / 45)) % 4
    sets = {
        "tread_l": ["[", "╱", "═", "╲"],
        "tread_r": ["]", "╱", "═", "╲"],
        "barrel":  ["║", "╱", "═", "╲"],
        "thin":    ["│", "╱", "─", "╲"],
    }
    return sets[kind][k]

class Canvas:
    def __init__(s, w, h):
        s.w, s.h = w, h
        s.ch = [[" "] * w for _ in range(h)]
        s.dots = [[0] * w for _ in range(h)]
    def glyph(s, x, y, c):
        cx, cy = int(math.floor(x)), int(math.floor(y))
        if 0 <= cx < s.w and 0 <= cy < s.h:
            s.ch[cy][cx] = c
    def dot(s, x, y):  # x, y in cells, fractional
        dx, dy = int(math.floor(x * 2)), int(math.floor(y * 4))
        cx, cy = dx // 2, dy // 4
        if 0 <= cx < s.w and 0 <= cy < s.h:
            bits = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]]
            s.dots[cy][cx] |= bits[dx % 2][dy % 4]
    def text(s):
        out = []
        for y in range(s.h):
            row = ""
            for x in range(s.w):
                c = s.ch[y][x]
                if c == " " and s.dots[y][x]:
                    c = chr(0x2800 + s.dots[y][x])
                row += c
            out.append(row)
        return out

def draw(model, heading_deg, cpm):
    """cpm: cells per metre across (down is half). Rover 0.7 m across."""
    size = int(cpm * 1.1) | 1
    hs = size // 2 + 1
    cv = Canvas(size + 2, hs + 1)
    ox, oy = (size + 2) / 2, (hs + 1) / 2
    h = math.radians(heading_deg)
    def w(lx, ly):  # local metres (x right, y forward) -> cells
        wx = lx * math.cos(h) + ly * math.sin(h)
        wy = lx * math.sin(h) - ly * math.cos(h)
        return ox + wx * cpm, oy + wy * cpm / 2
    for p in model:
        t = p[0]
        if t == "hull":  # Braille fill, a rounded plate
            r = p[1]
            n = 40
            for i in range(-n, n + 1):
                for j in range(-n, n + 1):
                    lx, ly = i / n * r, j / n * r
                    pass
            for k in range(160):
                a = k / 160 * 2 * math.pi
                # a superellipse: squarish plate with round corners
                c, sn = math.cos(a), math.sin(a)
                lx = 0.2 * math.copysign(abs(c) ** 0.5, c)
                ly = 0.27 * math.copysign(abs(sn) ** 0.5, sn)
                cv.dot(*w(lx, ly))
        elif t == "arc":  # Braille bumper arc at the nose
            r = p[1]
            for k in range(60):
                a = math.radians(-50 + k * 100 / 60)
                cv.dot(*w(r * math.sin(a), r * math.cos(a)))
        elif t == "whisker":  # Braille line from a side outwards
            side, reach = p[1], p[2]
            for k in range(40):
                f = k / 40
                cv.dot(*w(side * (0.25 + reach * f), 0.15 + 0.25 * f))
    for p in model:  # glyph parts on top
        t = p[0]
        if t in ("tread_l", "tread_r"):
            lx = -0.3 if t == "tread_l" else 0.3
            ang = h  # treads run along the heading
            for ly in [i / 40 * 0.6 - 0.3 for i in range(41)]:
                cv.glyph(*w(lx, ly), line_glyph(ang, t))
        elif t == "barrel":
            for ly in [0.28 + i / 10 * 0.2 for i in range(11)]:
                cv.glyph(*w(0, ly), line_glyph(h, "barrel"))
        elif t == "eye":
            cv.glyph(*w(p[1], p[2]), "o")
        elif t == "radar":
            cv.glyph(*w(0, -0.05), "╬")
        elif t == "lobber":
            cv.glyph(*w(0, -0.22), "@")
    return cv.text()

def sheet(title, model, cpm, headings):
    print(f"{title}  ({cpm} cells/m)")
    sprites = [draw(model, a, cpm) for a in headings]
    wd = max(len(r) for s in sprites for r in s) + 2
    print("".join(f"{a}°".ljust(wd) for a in headings))
    for i in range(len(sprites[0])):
        print("".join(s[i].ljust(wd) for s in sprites))
    print()

bare = [("hull", 0.32), ("tread_l",), ("tread_r",)]
gunner = bare + [("barrel",), ("radar",), ("eye", -0.15, 0.32), ("eye", 0.15, 0.32), ("lobber",)]
follower = bare + [("arc", 0.38), ("whisker", 1, 0.35), ("eye", 0.2, 0.0)]
heads = [0, 22, 45, 67, 90, 135, 180, 225, 270, 315]
for cpm in (4, 6, 10, 12):
    sheet("bare Mule", bare, cpm, heads)
    sheet("gunner", gunner, cpm, heads)
    sheet("wall follower", follower, cpm, heads)
