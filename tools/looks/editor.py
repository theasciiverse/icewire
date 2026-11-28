# The editor view: a rover facing up, zoomed far in, assembled from piece
# stamps (multi-cell glyph drawings) on a paint layer (cell backgrounds).
# Nothing rotates here, so mirroring a piece is flipping its stamp and
# swapping glyphs. Writes editor.ansi; render with ansi2png.py.
import os

HFLIP = dict(zip("◢◣[]()<>/\\╱╲▌▐▖▗▘▝▛▜▙▟◖◗┌┐└┘╔╗╚╝╓╖╙╜╒╕╘╛├┤╠╣╟╢╞╡╭╮╰╯▚▞┍┑┕┙┎┒┖┚",
                 "◣◢][)(><\\/╲╱▐▌▗▖▝▘▜▛▟▙◗◖┐┌┘└╗╔╝╚╖╓╜╙╕╒╛╘┤├╣╠╢╟╡╞╮╭╯╰▞▚┑┍┙┕┒┎┚┖"))

def mirror(stamp):
    return ["".join(HFLIP.get(c, c) for c in reversed(r)) for r in stamp]

C = {
    "tread": (120, 130, 140), "wheel": (170, 175, 180), "hull": (190, 215, 230),
    "rivet": (110, 140, 160), "gun": (235, 235, 235), "eye": (120, 230, 255),
    "radar": (150, 220, 150), "lobber": (240, 200, 120), "fin": (220, 80, 60),
    "light": (255, 80, 60), "antenna": (190, 215, 230), "number": (240, 240, 240),
}
PAINT = {"blue": (35, 80, 120), "amber": (200, 145, 30), "dark": (20, 45, 70)}

# piece stamps (drawn facing up); "." in a stamp is transparent
STAMPS = {
    "tread": [
        "╓───╖",
        "║▚▚▚║",
        "╟(●)╢",
        "║▞▞▞║",
        "║▚▚▚║",
        "╟(●)╢",
        "║▞▞▞║",
        "║▚▚▚║",
        "╟(●)╢",
        "║▞▞▞║",
        "║▚▚▚║",
        "╟(●)╢",
        "║▞▞▞║",
        "║▚▚▚║",
        "╟(●)╢",
        "╙───╜",
    ],
    "hull": [
        "╭────────────────────╮",
        "│·                  ·│",
        "│                    │",
        "│                    │",
        "│                    │",
        "│                    │",
        "│                    │",
        "│                    │",
        "│                    │",
        "│                    │",
        "│                    │",
        "│                    │",
        "│                    │",
        "│·                  ·│",
        "╰────────────────────╯",
    ],
    "turret": [
        "..┌─╨─┐..",
        "╭─┤ ● ├─╮",
        "╰─┤   ├─╯",
        "..└───┘..",
    ],
    "barrel": ["║"] * 8,
    "eye": ["╭o╮"],
    "radar": [
        "╭───╮",
        "(╳╳╳)",
        "╰─┬─╯",
        "..╨..",
    ],
    "lobber": [
        "┌───┐",
        "│ ◉ │",
        "└─┬─┘",
    ],
    "fin": ["◢", "█"],
    "light": ["▄▄"],
    "antenna": ["╷", "│", "│", "┴"],
    "number": ["╔═╗", "║7║", "╚═╝"],
}

# a rover: (stamp, col, row, colour key, mirrored?) on a 34 x 22 plate
W, H = 34, 22
PIECES = [
    ("tread", 1, 4, "tread", False), ("tread", 28, 4, "tread", True),
    ("hull", 6, 5, "hull", False),
    ("barrel", 16, 1, "gun", False),
    ("turret", 12, 9, "gun", False),
    ("eye", 8, 6, "eye", False), ("eye", 23, 6, "eye", True),
    ("radar", 8, 14, "radar", False),
    ("lobber", 21, 14, "lobber", False),
    ("number", 15, 14, "number", False),
    ("fin", 6, 19, "fin", False), ("fin", 27, 19, "fin", True),
    ("light", 9, 19, "light", False), ("light", 23, 19, "light", False),
    ("antenna", 25, 1, "antenna", False),
]
# paint: (col0, row0, col1, row1, colour); later on top
PAINT_AREAS = [
    (7, 6, 26, 18, "blue"),
    (15, 6, 18, 18, "amber"),
    (7, 6, 26, 6, "dark"), (7, 18, 26, 18, "dark"),
]

def compose():
    ch = [[" "] * W for _ in range(H)]
    fg = [[None] * W for _ in range(H)]
    bg = [[None] * W for _ in range(H)]
    for x0, y0, x1, y1, p in PAINT_AREAS:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                bg[y][x] = PAINT[p]
    for name, cx, cy, col, mir in PIECES:
        st = STAMPS[name]
        if mir:
            st = mirror(st)
        for dy, row in enumerate(st):
            for dx, g in enumerate(row):
                if g == "." or (g == " " and name == "hull"):
                    continue
                x, y = cx + dx, cy + dy
                if 0 <= x < W and 0 <= y < H:
                    ch[y][x] = g
                    fg[y][x] = C["rivet"] if g == "·" else C["wheel"] if g in "(●)" and name == "tread" else C[col]
    return ch, fg, bg

def ansi(ch, fg, bg):
    out = []
    for y in range(H):
        r = ""
        for x in range(W):
            e = ""
            if fg[y][x]:
                e += "\x1b[38;2;%d;%d;%dm" % fg[y][x]
            if bg[y][x]:
                e += "\x1b[48;2;%d;%d;%dm" % bg[y][x]
            r += e + ch[y][x] + "\x1b[0m"
        out.append(r)
    return out

if __name__ == "__main__":
    ch, fg, bg = compose()
    print("\n".join("".join(r) for r in ch))
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, "editor.ansi"), "w") as f:
        f.write("\n".join(ansi(ch, fg, bg)) + "\n")

# ---------------------------------------------------------------- arena
# The small arena version, made from the same pieces: paint sampled from
# the editor's cell backgrounds, each structural piece's outline in
# Braille, and key pieces kept as one glyph.
import math

EDITOR_CPM = 46          # editor cells per metre across (rows: half)
CENTRE = (17.0, 12.0)    # plate cell at the rover's centre
KEEP = {"eye": "o", "turret": "╬", "radar": "≈", "lobber": "@", "number": "7"}
OUTLINE = {"tread", "hull"}

def to_local(x, y):
    return (x - CENTRE[0]) / EDITOR_CPM, -(y - CENTRE[1]) / (EDITOR_CPM / 2)

def arena(heading, cpm=16):
    _, _, bg = compose()
    w, h = int(cpm * 1.5) | 1, int(cpm * 0.8) | 1
    cx0, cy0 = w // 2, h // 2
    th = math.radians(heading)
    c, s = math.cos(th), math.sin(th)
    def screen(lx, ly):
        return (lx * c + ly * s) * cpm, (lx * s - ly * c) * cpm / 2
    def local(sx, sy):
        wx, wy = sx / cpm, sy / (cpm / 2)
        return wx * c + wy * s, wx * s - wy * c
    def editor_bg(lx, ly):
        ex, ey = lx * EDITOR_CPM + CENTRE[0], -ly * EDITOR_CPM / 2 + CENTRE[1]
        x, y = math.floor(ex), math.floor(ey)
        return bg[y][x] if 0 <= x < W and 0 <= y < H else None
    paint = [[editor_bg(*local((px + 0.5) / 2 - cx0 - 0.5, (py + 0.5) / 2 - cy0 - 0.5)) for px in range(w * 2)] for py in range(h * 2)]
    dots = [[0] * w for _ in range(h)]
    dcol = [[None] * w for _ in range(h)]
    def dot(lx, ly, col):
        sx, sy = screen(lx, ly)
        dx, dy = cx0 * 2 + 1 + math.floor(sx * 2), cy0 * 4 + 2 + math.floor(sy * 4)
        x, y = dx // 2, dy // 4
        if 0 <= x < w and 0 <= y < h:
            dots[y][x] |= ((0x01, 0x02, 0x04, 0x40), (0x08, 0x10, 0x20, 0x80))[dx % 2][dy % 4]
            dcol[y][x] = col
    glyph = {}
    for name, px, py, col, mir in PIECES:
        st = STAMPS[name]
        sw, sh = max(len(r) for r in st), len(st)
        if name in OUTLINE:
            (ax, ay), (bx, by) = to_local(px, py), to_local(px + sw, py + sh)
            for i in range(121):
                t = i / 120
                for (x0, y0, x1, y1) in ((ax, ay, bx, ay), (ax, by, bx, by), (ax, ay, ax, by), (bx, ay, bx, by)):
                    dot(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, C[col])
        elif name == "barrel":
            (ax, ay), (bx, by) = to_local(px + 0.5, py), to_local(px + 0.5, py + sh)
            for i in range(41):
                t = i / 40
                dot(ax, ay + (by - ay) * t, C[col])
        elif name == "antenna":
            (ax, ay), (bx, by) = to_local(px + 0.5, py), to_local(px + 0.5, py + sh)
            for i in range(41):
                t = i / 40
                dot(ax, ay + (by - ay) * t, C[col])
        elif name in KEEP:
            lx, ly = to_local(px + sw / 2, py + sh / 2)
            sx, sy = screen(lx, ly)
            x, y = cx0 + round(sx), cy0 + round(sy)
            while (x, y) in glyph:
                x += 1 if sx >= 0 else -1
            glyph[(x, y)] = (KEEP[name], C[col])
    rows = []
    for y in range(h):
        r = ""
        for x in range(w):
            q = [paint[y * 2][x * 2], paint[y * 2][x * 2 + 1], paint[y * 2 + 1][x * 2], paint[y * 2 + 1][x * 2 + 1]]
            cnt = {}
            for v in q:
                if v:
                    cnt[v] = cnt.get(v, 0) + 1
            bgc = max(cnt, key=cnt.get) if cnt and sum(cnt.values()) >= 2 else None
            if (x, y) in glyph:
                g, f = glyph[(x, y)]
            elif dots[y][x]:
                g, f = chr(0x2800 + dots[y][x]), dcol[y][x]
            elif cnt:
                order = sorted(cnt, key=cnt.get, reverse=True)
                f = order[0]
                bgc = order[1] if len(order) > 1 else None
                bits = sum(1 << i for i, v in enumerate(q) if v == f)
                g = " ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█"[bits]
            else:
                g, f, bgc = " ", None, None
            e = ("\x1b[38;2;%d;%d;%dm" % f if f else "") + ("\x1b[48;2;%d;%d;%dm" % bgc if bgc else "")
            r += e + g + "\x1b[0m"
        rows.append(r)
    return rows

def sheet(heads, cpm, path):
    blocks = [arena(a, cpm) for a in heads]
    out = []
    for i in range(len(blocks[0])):
        out.append("   ".join(b[i] for b in blocks))
    with open(path, "w") as f:
        f.write("\n".join(out) + "\n")
