# Prototype: glyph-built rovers at 8 headings. N, NE, E are drawn by hand;
# the other five come from mirroring with glyph swap tables.
HFLIP = dict(zip("[]()<>/\\╱╲▌▐▖▗▘▝▛▜▙▟◖◗┌┐└┘╔╗╚╝╓╖╙╜╒╕╘╛├┤╠╣◤◥◣◢⌐¬",
                 "][)(><\\/╲╱▐▌▗▖▝▘▜▛▟▙◗◖┐┌┘└╗╔╝╚╖╓╜╙╕╒╛╘┤├╣╠◥◤◢◣¬⌐"))
VFLIP = dict(zip("/\\╱╲▀▄▖▗▘▝▛▜▙▟┌┐└┘╔╗╚╝╓╖╙╜╒╕╘╛┬┴╦╩◤◥◣◢^v▲▼╽╿",
                 "\\/╲╱▄▀▘▝▖▗▙▟▛▜└┘┌┐╚╝╔╗╙╜╓╖╘╛╒╕┴┬╩╦◣◢◤◥v^▼▲╿╽"))

def hflip(rows):
    return ["".join(HFLIP.get(c, c) for c in reversed(r)) for r in rows]

def vflip(rows):
    return ["".join(VFLIP.get(c, c) for c in r) for r in reversed(rows)]

def eight(n, ne, e):
    se = vflip(ne)
    return {"N": n, "NE": ne, "E": e, "SE": se, "S": vflip(n),
            "SW": hflip(se), "W": hflip(e), "NW": hflip(ne)}

def sheet(title, sprites):
    print(title)
    order = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
    w = max(len(r) for s in sprites.values() for r in s) + 3
    print("".join(h.ljust(w) for h in order))
    for i in range(len(sprites["N"])):
        print("".join(sprites[h][i].ljust(w) for h in order))
    print()

# --- 5x3: bare Mule (tracks as wheel covers, a hull)
sheet("5x3 bare Mule", eight(
    ["[▄▄▄]",
     "[███]",
     "[▀▀▀]"],
    [" ▗▄▖ ",
     "▟██▛ ",
     "▝▀▘  "],
    ["▄▄▄▄ ",
     "████▌",
     "▀▀▀▀ "]))

# --- 5x3: gunner with radar and nose rangers
sheet("5x3 gunner + radar + two nose rangers", eight(
    ["◉ ║ ◉",
     "[█╪█]",
     "[▀▀▀]"],
    [" ▗▄╱◉",
     "▟█╪▛ ",
     "▝▀▘  "],
    ["▄▄▄▄◉",
     "██╪█═",
     "▀▀▀▀◉"]))

# --- 7x4 (3x zoom): room for proper wheel covers and mounts
sheet("7x4 bare Mule", eight(
    [" ▗▄▄▄▖ ",
     "[▐███▌]",
     "[▐███▌]",
     " ▝▀▀▀▘ "],
    ["  ▗▄▄▖ ",
     " ▗███▛ ",
     "▗███▛  ",
     " ▀▀▘   "],
    ["▄▄▄▄▄  ",
     "▐████▙ ",
     "▐████▛ ",
     "▀▀▀▀▀  "]))

sheet("7x4 gunner + lobber + radar + nose rangers", eight(
    ["◉  ║  ◉",
     "[▐█╪█▌]",
     "[▐▓●▓▌]",
     " ▝▀▀▀▘ "],
    ["  ▗▄▄╱ ",
     " ▗█╪▛ ◉",
     "▗█●█▛  ",
     " ▀▀▘   "],
    ["▄▄▄▄▄ ◉",
     "▐▓█╪██═",
     "▐▓●███ ",
     "▀▀▀▀▀ ◉"]))
