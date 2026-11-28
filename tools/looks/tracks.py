# Track styles from box-drawing and other glyphs. Each style has a left
# and right glyph per heading, ordered N NE E SE S SW W NW, and a second
# frame so treads can roll (alternate rows swap frames as the rover moves).
STYLES = {
    # name: (left N..NW, right N..NW, rolling frame left, rolling frame right)
    "bracket (today)":  ("[╱═╲[╱═╲", "]╱═╲]╱═╲", None, None),
    "tank tread":       ("╟╱╤╲╟╱╧╲", "╢╱╧╲╢╱╤╲", "╠╱╦╲╠╱╩╲", "╣╱╩╲╣╱╦╲"),
    "heavy tread":      ("┣╱┳╲┣╱┻╲", "┫╱┻╲┫╱┳╲", "╋╱╋╲╋╱╋╲", "╋╱╋╲╋╱╋╲"),
    "double rail":      ("║╱═╲║╱═╲", "║╱═╲║╱═╲", "╫╱╪╲╫╱╪╲", "╫╱╪╲╫╱╪╲"),
    "chain":            ("┋╱┅╲┋╱┅╲", "┋╱┅╲┋╱┅╲", "┊╱┄╲┊╱┄╲", "┊╱┄╲┊╱┄╲"),
    "block tread":      ("▐╱▄╲▐╱▀╲", "▌╱▀╲▌╱▄╲", None, None),
    "wheels":           ("o╱o╲o╱o╲", "o╱o╲o╱o╲", None, None),
    "big wheels":       ("◖╱◠╲◗╱◡╲", "◗╱◡╲◖╱◠╲", None, None),
    "skis / runners":   ("│╱─╲│╱─╲", "│╱─╲│╱─╲", None, None),
    "legs":             ("╽╱╼╲╿╱╾╲", "╽╱╾╲╿╱╼╲", "╿╱╾╲╽╱╼╲", "╿╱╼╲╽╱╾╲"),
    "hover skirt":      ("░░░░░░░░", "░░░░░░░░", "▒▒▒▒▒▒▒▒", "▒▒▒▒▒▒▒▒"),
}

def g(s, k):
    return s[k]

def rover(left, right, k, frame_l=None, frame_r=None, roll=0):
    """A bare 7x5 rover facing heading index k (0 N, 1 NE, 2 E)."""
    def tl(i):
        return g(frame_l, k) if frame_l and (i + roll) % 2 else g(left, k)
    def tr(i):
        return g(frame_r, k) if frame_r and (i + roll) % 2 else g(right, k)
    if k in (0, 4):  # N or S: treads down the sides
        rows = []
        for i in range(5):
            mid = "┌───┐" if i == 0 else "└───┘" if i == 4 else "│   │"
            rows.append(f"{tl(i)}{mid}{tr(i)}")
        return rows
    if k in (2, 6):  # E or W: treads along top and bottom
        top = "".join(tl(i) for i in range(9))
        bot = "".join(tr(i) for i in range(9))
        return [top, " ┌─────┐ ", " │     │ ", " └─────┘ ", bot]
    # NE: treads as diagonal lines either side of a diamond-ish hull
    a, b = tl(0), tr(0)
    return [f"   {a}   ", f"  {a} ╱╲ ", f" {a} ╱  ╲{b}", f"   ╲  ╱{b} ", f"    ╲╱{b}  "]

for name, (l, r, fl, fr) in STYLES.items():
    blocks = [rover(l, r, k, fl, fr) for k in (0, 1, 2)]
    rolled = rover(l, r, 0, fl, fr, roll=1) if fl else None
    print(name + ("   (rolls: N shown in both frames)" if fl else ""))
    for i in range(5):
        line = "   ".join(b[i].ljust(9) for b in blocks)
        if rolled:
            line += "   " + rolled[i]
        print("  " + line)
    print()
