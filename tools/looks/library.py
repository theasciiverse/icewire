# Prototype: a library of ready-made pieces, picked and placed on a hull
# grid. Each piece has one glyph per 45 degree heading (N, NE, E, SE, S,
# SW, W, NW, as CDDA does), drawn once by us; a mirrored twin is made by
# swapping glyphs, so left and right pieces come in pairs.
import math

# glyph strings: N NE E SE S SW W NW (the direction the rover faces)
LIBRARY = {
    # function pieces: the look of a real part
    "tread":      {"g": "[╱═╲[╱═╲", "fn": "track",   "twin": "tread.r"},
    "tread.r":    {"g": "]╱═╲]╱═╲", "fn": "track"},
    "tread.round": {"g": "(╱─╲(╱─╲", "fn": "track", "twin": "tread.round.r"},
    "tread.round.r": {"g": ")╱─╲)╱─╲", "fn": "track"},
    "barrel":     {"g": "║╱═╲║╱═╲", "fn": "pellet gun"},
    "barrel.twin": {"g": "╫╳╪╳╫╳╪╳", "fn": "pellet gun"},
    "lobber":     {"g": "@@@@@@@@", "fn": "lobber"},
    "eye":        {"g": "oooooooo", "fn": "ranger"},
    "lens":       {"g": "◦◦◦◦◦◦◦◦", "fn": "ranger"},
    "radar":      {"g": "╬╬╬╬╬╬╬╬", "fn": "radar"},
    "dish":       {"g": "⌒⌒)⌒⌣⌣(⌒", "fn": "radar"},
    # decoration pieces
    "fin":        {"g": "▏╲─╱▏╲─╱", "twin": "fin.r"},
    "fin.r":      {"g": "▕╱─╲▕╱─╲"},
    "light":      {"g": "▪▪▪▪▪▪▪▪"},
    "antenna":    {"g": "╿╿╿╿╿╿╿╿"},
    "hull.edge":  {"g": "─╲│╱─╲│╱"},   # an edge running across the rover
    "hull.side":  {"g": "│╱─╲│╱─╲"},   # an edge running along the rover
    "corner.fl":  {"g": "┌┌┐┐┘┘└└", "twin": "corner.fr"},
    "corner.fr":  {"g": "┐┐┘┘└└┌┌"},
    "corner.bl":  {"g": "└└┌┌┐┐┘┘", "twin": "corner.br"},
    "corner.br":  {"g": "┘┘└└┌┌┐┐"},
}

# The hull grid: 7 across, 7 along, each step 0.1 m; (0, 0) is the middle,
# +row is forward. A placement is (piece, col, row).
STEP = 0.1

def glyph(piece, heading_deg):
    k = round((heading_deg % 360) / 45) % 8
    # the string is ordered N NE E SE S SW W NW going clockwise
    return LIBRARY[piece]["g"][k]

def mirror(placements):
    """Mirror mode: every piece off the centre line gets its twin opposite."""
    out = list(placements)
    for p, c, r in placements:
        if c != 0:
            twin = LIBRARY[p].get("twin")
            out.append((twin or p, -c, r))
    return out

def draw(placements, heading_deg, cpm=12):
    w, h = 13, 7
    grid = [[" "] * w for _ in range(h)]
    th = math.radians(heading_deg)
    for p, c, r in placements:
        lx, ly = c * STEP, r * STEP
        wx = lx * math.cos(th) + ly * math.sin(th)
        wy = lx * math.sin(th) - ly * math.cos(th)
        x = int(math.floor(w / 2 + wx * cpm))
        y = int(math.floor(h / 2 + wy * cpm / 2))
        if 0 <= x < w and 0 <= y < h:
            grid[y][x] = glyph(p, heading_deg)
    return ["".join(r) for r in grid]

def sheet(title, placements, heads=(0, 45, 90, 135, 180, 225, 270, 315)):
    print(title)
    blocks = [draw(placements, a) for a in heads]
    print("".join(f"{a}°".ljust(15) for a in heads))
    for i in range(len(blocks[0])):
        print("".join(b[i].ljust(15) for b in blocks))
    print()

def tread_line(piece, col):
    return [(piece, col, r) for r in range(-3, 4)]

# A gunner: placed on the left only, mirror mode adds the right side.
left = tread_line("tread", -3) + [
    ("corner.fl", -2, 3), ("hull.edge", -1, 3), ("barrel", 0, 3), ("barrel", 0, 4),
    ("hull.side", -2, 1), ("hull.side", -2, -1),
    ("corner.bl", -2, -3), ("hull.edge", -1, -3), ("hull.edge", 0, -3),
    ("eye", -1, 2), ("radar", 0, 0), ("lobber", 0, -2),
]
sheet("gunner: placed on the left half, mirror mode makes the right", mirror(left))

# A scout: round treads, a lens, fins, an antenna, a tail light; one-sided
# extras (a right-hand eye for wall following) placed after mirroring.
left = tread_line("tread.round", -3) + [
    ("corner.fl", -2, 2), ("hull.edge", -1, 2), ("hull.edge", 0, 2),
    ("corner.bl", -2, -2), ("hull.edge", -1, -2), ("light", 0, -2),
    ("fin", -4, -3), ("antenna", -1, -1),
]
scout = mirror(left) + [("lens", 2, 0), ("lens", 0, 3)]
sheet("scout: round treads, fins, antenna, light; a lens on the right only", scout)
