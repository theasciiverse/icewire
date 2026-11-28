# Other drawing families for the same rover model, for comparison.
import math

# A rover as shapes in local metres (x right, y forward). Each shape has a
# "material" so pixel renderers can colour it.
def gunner_shapes():
    s = []
    # treads: rectangles either side
    s.append(("rect", -0.38, -0.30, -0.24, 0.30, "T"))
    s.append(("rect", 0.24, -0.30, 0.38, 0.30, "T"))
    # hull plate
    s.append(("rect", -0.22, -0.26, 0.22, 0.26, "H"))
    # turret ring and barrel
    s.append(("disc", 0.0, 0.02, 0.10, "G"))
    s.append(("rect", -0.03, 0.05, 0.03, 0.48, "G"))
    # radar dish at the back
    s.append(("disc", 0.0, -0.18, 0.06, "R"))
    # nose eyes
    s.append(("disc", -0.15, 0.24, 0.035, "E"))
    s.append(("disc", 0.15, 0.24, 0.035, "E"))
    return s

def inside(shape, x, y):
    if shape[0] == "rect":
        _, x0, y0, x1, y1, _m = shape
        return x0 <= x <= x1 and y0 <= y <= y1
    _, cx, cy, r, _m = shape
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r

def sample(shapes, lx, ly):
    m = None
    for sh in shapes:
        if inside(sh, lx, ly):
            m = sh[-1]
    return m

def raster(shapes, heading, cpm, sx, sy):
    """Pixel grid: sx, sy sub-pixels per cell (half blocks 1x2,
    quadrants 2x2, sextants 2x3, Braille 2x4)."""
    w, h = int(cpm * 1.3) | 1, int(cpm * 0.65) | 1
    pw, ph = w * sx, h * sy
    th = math.radians(heading)
    grid = [[None] * pw for _ in range(ph)]
    for py in range(ph):
        for px in range(pw):
            # pixel centre in metres, screen frame (cells are 1 x 2 metres-ratio)
            wx = ((px + 0.5) / sx - w / 2) / cpm
            wy = ((py + 0.5) / sy - h / 2) / (cpm / 2)
            # world -> local (inverse of heading rotation; 0 = up, clockwise)
            lx = wx * math.cos(th) + wy * math.sin(th)
            ly = wx * math.sin(th) - wy * math.cos(th)
            grid[py][px] = sample(shapes, lx, ly)
    return grid, w, h

def halfblocks(grid, w, h):
    # 1x2 pixels per cell; with colour each half can be any material.
    # Here: show shape only, and the material letter where both halves agree.
    out = []
    for cy in range(h):
        row = ""
        for cx in range(w):
            t, b = grid[cy * 2][cx], grid[cy * 2 + 1][cx]
            row += {(False, False): " ", (True, False): "▀", (False, True): "▄", (True, True): "█"}[(t is not None, b is not None)]
        out.append(row)
    return out

SEXT = {}
def sextant(bits):
    # bits: 6 booleans, rows top to bottom, left then right
    v = sum(1 << i for i, b in enumerate(bits) if b)
    if v == 0: return " "
    if v == 63: return "█"
    if v == 21: return "▌"
    if v == 42: return "▐"
    # U+1FB00 skips the two that equal half blocks
    n = v - 1
    if v > 21: n -= 1
    if v > 42: n -= 1
    return chr(0x1FB00 + n)

def sextants(grid, w, h):
    out = []
    for cy in range(h):
        row = ""
        for cx in range(w):
            bits = []
            for ry in range(3):
                for rx in range(2):
                    bits.append(grid[cy * 3 + ry][cx * 2 + rx] is not None)
            row += sextant(bits)
        out.append(row)
    return out

def braille(grid, w, h):
    B = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]]
    out = []
    for cy in range(h):
        row = ""
        for cx in range(w):
            v = 0
            for ry in range(4):
                for rx in range(2):
                    if grid[cy * 4 + ry][cx * 2 + rx] is not None:
                        v |= B[ry][rx]
            row += chr(0x2800 + v) if v else " "
        out.append(row)
    return out

def materials(grid, w, h, sx, sy):
    # one letter per cell: the most common material, to show colour regions
    out = []
    for cy in range(h):
        row = ""
        for cx in range(w):
            c = {}
            for ry in range(sy):
                for rx in range(sx):
                    m = grid[cy * sy + ry][cx * sx + rx]
                    if m: c[m] = c.get(m, 0) + 1
            row += max(c, key=c.get) if c else "·"
        out.append(row)
    return out

def show(title, fn, sx, sy, cpm, heads):
    print(f"{title} ({cpm} cells/m)")
    blocks = []
    for a in heads:
        g, w, h = raster(gunner_shapes(), a, cpm, sx, sy)
        blocks.append(fn(g, w, h) if fn is not materials else materials(g, w, h, sx, sy))
    wd = max(len(r) for b in blocks for r in b) + 2
    print("".join(f"{a}°".ljust(wd) for a in heads))
    for i in range(len(blocks[0])):
        print("".join(b[i].ljust(wd) for b in blocks))
    print()

heads = [0, 30, 45, 90, 160, 225]
show("half blocks, shape only (colour would mark each part)", halfblocks, 1, 2, 12, heads)
show("which part fills each cell, for colouring (T tread, H hull, G gun, R radar, E eye)", materials, 1, 2, 12, heads)
show("sextants 2x3", sextants, 2, 3, 12, heads)
show("Braille 2x4 filled", braille, 2, 4, 12, heads)
show("close-up for cards and the builder: half blocks", halfblocks, 1, 2, 28, [0, 45])
