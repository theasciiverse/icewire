# Rover looks: an exploration

David's idea (2026-11-28): rovers should stop being Braille blobs. They
should be built from parts drawn in glyphs, where each part shows what it
does, and players should be able to put together, decorate and own their
rover's look. Zooming the arena in and scrolling more is fine; a small
scale in play and a zoomed-in scale while building is fine.

**Built in 0.6.0 (2026-11-28, overnight).** The direction below, revised
twice in the conversation, became the game: a detailed, stationary glyph
editor beside the bench (`src/build.rs`), a library of pieces with twins
and swaps (`src/hull.rs`), the arena drawn small from the same pieces in
Braille over quadrant paint with key glyphs (`src/ui.rs`, `draw_rover`),
the build driving the rover (`src/chassis.rs`), three chassis, hand
drawing and paint schemes. What did not make it: a test pad (r runs any
challenge from the hull), logic boards in a cutaway, damage that takes
parts off (hits only scorch the paint), versus cards before a battle.

This note is the exploration, not a decision: what we have, what others
have done, every way of drawing we tried (with real output from the
prototypes in `tools/looks/`, rerun them with `python3 tools/looks/<file>`),
what building could mean as gameplay and as creativity, and the questions
that decide it.

## Where we are

Checked in the code on 2026-11-28:

- Every rover is the same Mule: a disc of radius 0.35 m (`sim.rs`,
  `RADIUS`). The arena draws 4 cells per metre across and 2 down (a tile
  is 4x2 cells, 8x8 Braille dots), so a rover is about 3x1.5 cells: a dot
  disc with a heading line.
- Parts have no mass, size or place on the hull. The only physical hint is
  the mount (nose, right, tail, left) on bumpers, whiskers and rangers.
  Slots: eight sensors, thirty logic parts, one of each drive part and each
  weapon.
- The game already uses true colour, box drawing and Braille; it uses no
  quadrants, sextants or symbols like `●` today.
- Ratatui 0.30 (our version) has canvas markers for `HalfBlock`,
  `Quadrant`, `Sextant` and `Octant` besides Braille (read in
  ratatui-core 0.1.2, `symbols/marker.rs`).
- Arenas are 15 to 43 tiles wide and 13 to 21 high: at 3x zoom the largest
  is 516x126 cells, so a camera that follows and scrolls is a must, and in
  battles the other rover is often off screen.

## What others have done

Sources for each point are in the research notes at the end.

**Cataclysm: Dark Days Ahead** is the closest precedent, and we have its
source in `games/cataclysm-dda`. Every vehicle part variant carries a
string of **8 symbols, one per 45 degree facing, and 8 more for when it is
broken** (`vpart_variant::get_symbol`, `veh_type.cpp`). Its wheels are
`│\─/│\─/`: exactly a wheel cover going from `[` to `/`. Variants are
cosmetic (`frame#nw`). Positions are not rotated but sheared: a `tileray`
steps along the heading like Bresenham, facing rounds to 15 degrees, and a
turned vehicle is a skewed copy of its grid, with no holes but with gaps on
diagonals that players complain about.

**Asciicker** draws characters as hand-made REXPaint frames, 8 angles each,
and its look follows equipment: one sheet per combination of armour,
helmet, shield and weapon (25 player sheets). Beautiful, and a warning:
pre-drawn frames multiply with every slot.

**Cogmind** has 1,000+ parts with ASCII art in the interface but no art for
the assembled robot on the map; the developer said none is planned.

**notcurses** treats images as pixels and draws them with a chosen
"blitter": half blocks, quadrants, sextants, octants, Braille or real
pixels. Twistty in our catalogue uses it.

**Building games** (graphical) and what they teach:

- *Nimbatus*: drones from physical parts, programmed with logic parts, very
  close to Icewire. Each part shows its state on the part itself. The
  developers removed starter drones because players copied them.
- *Besiege*: logic gates and sensors came late; symmetry modes with
  mirrored delete; a stress view during test runs; 200,000+ machines on
  the Workshop. Praised tools, criticised for little guidance.
- *Cosmoteer*: tile-grid ship editor with mirror, brushes and fill in both
  build and paint modes, decals on colour layers; ships are shared as PNG
  images with the design hidden in the pixels.
- *Captain Forever*: parts snap on during the fight, a lopsided ship flies
  in circles, and part colour shows its grade so you size up an enemy at a
  glance.
- *Reassembly*, *Avorion*, *Robocraft*: how a ship flies comes from where
  thrusters and mass sit; ships break apart where hit; Avorion paints per
  block. Reassembly's builder was praised more than its combat.
- *StarMade* and *KSP*: symmetry planes (up to 8 blocks at once, mirrored
  orientation); KSP shows centre of mass and lift while building.
- *Carnage Heart* (1995): design the robot, program it as a flowchart of
  chips, never steer it. Building with a gamepad was slow and painful.

**Which glyphs terminals can draw** (researched 2026-11-28): half blocks,
quadrants and Braille work everywhere. Sextants (Unicode 13) are drawn
natively by kitty, foot, Alacritty, Ghostty, VTE, iTerm2, Windows Terminal
and WezTerm (with `custom_block_glyphs`). Octants (Unicode 16) work in
kitty, foot, Ghostty and VTE, but not WezTerm stable, Konsole, or Windows
Terminal without a recent Cascadia. On this machine only Noto Sans
Symbols2 covers sextants as a font, and nothing covers octants.

## Ways of drawing a rover, tried

### A. Hand-drawn sprites per heading (`sprites.py`)

Draw N, NE and E; get the other five by mirroring with glyph swap tables
(`[`↔`]`, `╱`↔`╲`, `▀`↔`▄`). Box-glyph version, 7x3:

```
N         NE        E         SE        S         SW        W         NW
[o─║─o]     ╱─╱╱o   ══════o   ╲@╲       [┌─@─┐]       ╱@╱   o══════   o╲╲─╲
[│ ╬ │]    ╱╬╱      │@ ╬ ├═    ╲╬╲      [│ ╬ │]      ╱╬╱    ═┤ ╬ @│      ╲╬╲
[└─@─┘]   ╱@╱       ══════o     ╲─╲╲o   [o─║─o]   o╱╱─╱     o══════       ╲@╲
```

Crisp and fully art-directed. But **mirroring breaks asymmetric rovers**:
a whisker on the right turns up on the left at S, SE and SW. Correct
headings need every heading drawn per combination of parts, which is
Asciicker's sheet explosion. Good for the chassis outline, not for parts.

### B. The rover as a model, glyphs picked by angle (`model.py`)

The rover is a list of parts, each with a place and direction on the hull.
Each frame the model is turned by the exact heading and every part is drawn
with the glyph for its angle (CDDA's 8 symbols, applied per part): treads
`[ ╱ ═ ╲`, barrel `║ ╱ ═ ╲`; plus Braille for thin and round things (hull
outline, whiskers, bumper arc). Gunner at 12 cells per metre (3x today):

```
0°               45°              90°              180°
       ║             ╱╱   ╱
   [ o⠒║⠒o ]       ╱╱╱⠖o╱╱╱        ═════════         ] ⡴⠒@⠒⢦ [
   [ ⡇   ⠸ ]      ╱╱╱⠎    ⢹o         ⡏     ⢹o         ] ⠇ ╬ ⠸ [
   [ ⡆ ╬ ⢸ ]      ╱ ⣇@ ╬ ⡰╱╱╱        @ ╬   ═o══       ] ⡇   ⢸ [
   [ ⠳⠤@⠤⠞ ]         ⠱⠤⠴╱╱╱        ═════════         ] o⠤║⠤o [
```

Wall follower (right whisker, right ranger, bumper all round) keeps its
whisker on its right at every angle:

```
0°               90°               180°               270°
     ⣀⣠⠤⣄⣀   ⢀⡤                                       ⠰⣄
   [⠞⡵⠒⠒⠒⢮⢓]⠞⠉    ═════════⣄         ] ⡴⠒⠒⠒⢦ [            ⣠═⣳⣀o⣀⣀═
   [ ⡇   ⠸⠈]       ⡏     ⢹⠸⡄        ]⣀o   ⢸ [            ⢠⠇⡏     ⢹
   [ ⡆   o ]       ⣇     ⣸⢰⠃       ⣀⡴]⢥⡳⠤⠤⠤⢞⡴[          ⠘⡆⣇     ⣸
   [ ⠳⠤⠤⠤⠞ ]       ════o════         ⠚⠁   ⠉⠙⠒⠋⠉
```

The same model at today's scale (4 cells/m) is still a crisp 3x2, and the
gunner is recognisable:

```
0°       45°      90°      180°
  o║o     ╱╱oo     ══o      ]@[
  [@]     ╱@╬╱╱    @╬o═     o║o
```

Lessons from the iterations: a solid Braille hull is the blob again (an
outline works); treads must be walked cell by cell or they come out
dotted; diagonals come out two or three glyphs wide (`╱╱╱`), which reads as
a track. Any heading, any zoom, any combination of parts, no art per
combination. The art is in the per-part glyph sets, which players could
choose between.

### C. Pixels: rasterise the model (`families.py`)

Fill shapes (treads, hull, turret, dish) and sample them per sub-pixel.
Without colour all of these are blobs again; with colour, each part is its
own region. Which part fills each cell at 12 cells/m:

```
0°               45°              90°
·······G·······  ···············  ···············
···TT··G··TT···  ·····TTTE·GG···  ····TTTTTTT····
···TTHHGHHTT···  ···TTTHHHGG····  ····HHHHHHH····
···TTHGGGHTT···  ··TTHHHGGHETT··  ····HRHGGHH····
···TTHHRHHTT···  ·····RRHHHTT···  ····HHHHHHE····
···TT·····TT···  ·······HTT·····  ····TTTTTTT····
```

- *Half blocks* (1x2 pixels, two colours per cell): true colour pixel art,
  about 12x12 pixels a rover. Smooth rotation, painting is natural (a
  pixel per paint stroke), works everywhere.
- *Sextants* (2x3) give the crispest silhouettes, one colour per cell;
  font support is broad but not universal.
- *Braille filled* is the current blob, larger.
- *Close-up* at 28 cells/m in half blocks is a proper picture of the
  rover, good for cards and the builder.

Pixels lose what glyphs give: the `[` that reads as a wheel cover, the `o`
that reads as an eye. They win on smooth turning and on painting.

### D. Free-hand glyph art, rotated (`freehand.py`)

The player draws freely, facing north; the game turns each glyph into a
small bitmap, rotates it, and matches glyphs back (as chafa does):

```
0°          20°         45°         90°         180°
    │            ╱         ╴  ▗                 [┌───┐]
 [┌─┼─┐]      ┌▀┌╲▄      ╴╱▘▐┐▘      │   │      [│ ┬ │]
 [│ o │]     ▗▘ [ ┘      ╲  ▘▗┘╶     │   │      [└─┼─┘]
 [└───┘]       ──╱]       ▝─╱╶       · · ·         │
```

Exact at 0 and 180, mush at 20 and 45, and at 90 the wheel covers vanish:
a sideways `[` matches no glyph. **Glyphs carry meaning, not just shape**,
so they cannot be rotated like pixels. Free-hand art belongs where nothing
rotates freely: the builder, cards, the garage, story scenes, or a deck
layer turned in 90 degree steps.

### E. Mixes worth considering

- **B on top of C**: a coloured half-block hull underneath, glyph parts on
  top (a cell holds one character, so a part glyph takes the cell and uses
  the hull colour as its background). Colour pixel body, readable parts.
- **Level of detail by zoom**: overview at 4 cells/m (B, tiny), play at 10
  to 12 cells/m (B or B+C), close-up at 24 to 30 cells/m for cards and the
  builder (C in half blocks plus glyph labels, or free-hand art).
- **Snapped headings**: draw at 16 headings and pick the nearest, as CDDA
  rounds to 15 degrees, so the look does not flicker while the rover wobbles.
- **Sub-cell positions**: glyphs jump a cell at a time (8 cm across, 17 cm
  down at 12 cells/m); Braille parts, shots and trails stay smooth on top.

## A library of ready-made pieces (David's direction, 2026-11-28)

To keep it simple for players: a library of ready-made pieces, picked and
placed on the hull, with mirrored twins where it applies. We draw each
piece once for every heading (CDDA's 8 glyphs per part); players never
draw per angle. Prototype in `tools/looks/library.py`: a 7x7 hull grid,
pieces placed on the left half, mirror mode adding the right.

```
gunner      0°             90°            180°           270°
          [ ┌─║─┐ ]       ═ ═════ ═       ] ┌───┐ [       ═ ═════ ═
          [ │o o│ ]       │  ─ ─o │       ] │ @ │ [       │ o─ ─  │
          [   ╬   ]       │ @ ╬   ══      ]   ╬   [      ══   ╬ @ │
          [ │ @ │ ]       │  ─ ─o │       ] │o o│ [       │ o─ ─  │
          [ └───┘ ]       ═ ═════ ═       ] └─║─┘ [       ═ ═════ ═
```

How it could work:

- **Function pieces** are the looks of real parts: every part fitted on the
  bench needs a piece of its function on the hull (a tread for each track,
  a barrel for the pellet gun, an eye or lens for a ranger, a mast or dish
  for the radar). Fitting a part places a default piece; the library offers
  other pieces of the same function to swap in, and the player moves it
  within where that part may sit (a nose ranger stays at the nose).
- **Decoration pieces** are free: hull edges and corners, fins, lights,
  antennas, stripes. The sim never reads them.
- **Twins**: pieces with a side (`tread`/`tread.r`, `fin`/`fin.r`,
  corners) name their twin; mirror mode places the twin opposite, and a
  one-sided piece (a right-hand eye for wall following) is placed after.
- **Sets**: pieces come in styles (square `[ ]`, round `( )`, heavy) so a
  rover can be consistent with one choice.
- **Auto-dress**: a rover with no look placed gets one from its parts,
  so nobody has to visit the editor.

What the prototype showed: the four main headings are clean; the
diagonals read but are rough, with gaps and two pieces wanting one cell.
The grid steps (0.1 m) do not match cells (8 cm across, 17 cm down at
12 cells/m), so lines get holes (`═ ═════ ═`). Fixes to try: lay the hull
grid out in cells at heading 0 and turn it the way CDDA does (sheared, so
no holes), give pieces a priority for shared cells, and let Braille draw
the hull outline under the pieces at diagonals.

## The direction, revised (David, 2026-11-28, later)

The editor is the **highly detailed, highly zoomed** glyph version; the
arena is the **small Braille** version, made from the same pieces.

- **Editor** (`tools/looks/editor.py`, picture `editor.png`, or
  `cat tools/looks/editor.ansi`): the rover facing up on a plate of about
  34x22 cells, about 46 cells per metre, so a piece is a small drawing of
  its own: treads with road wheels and links, a hull with rivets, a turret
  ring, a radar dish on its mast, a lobber, eye sensors, fins, tail lights,
  an aerial, a number plate. Paint is cell background colour under the
  glyphs. Nothing rotates, so a mirrored piece is its stamp flipped with
  glyphs swapped (`╓`/`╖`, `◢`/`◣`, `[`/`]`).

  ```
                  ║        ╷
   ╓───╖          ║        ┴  ╓───╖
   ║▚▚▚║╭─────────║──────────╮║▞▞▞║
   ╟(●)╢│·╭o╮     ║      ╭o╮·│╟(●)╢
   ║▞▞▞║│       ┌─╨─┐        │║▚▚▚║
   ║▚▚▚║│     ╭─┤ ● ├─╮      │║▞▞▞║
   ╟(●)╢│     ╰─┤   ├─╯      │╟(●)╢
   ║▞▞▞║│       └───┘        │║▚▚▚║
   ║▚▚▚║│ ╭───╮  ╔═╗   ┌───┐ │║▞▞▞║
   ╟(●)╢│ (╳╳╳)  ║7║   │ ◉ │ │╟(●)╢
   ║▞▞▞║│ ╰─┬─╯  ╚═╝   └─┬─┘ │║▚▚▚║
   ╙───╜◢──▄▄────────────▄▄──◣╙───╜
  ```

- **Arena** (`arena16.png`): paint sampled from the editor's backgrounds,
  structural pieces (treads, hull) as Braille outlines, barrel and aerial
  as Braille lines, key pieces kept as one glyph each (eyes `o`, turret
  `╬`, radar `≈`, lobber `@`, number `7`). The plate is 32 cells across the
  treads and 16 rows down for 0.7 m, the same aspect as the arena, so the
  mapping is direct. What you paint in the editor is what drives in the
  arena.

### Logic and hull together (David, 2026-11-28)

- **Side by side when the terminal is large enough**, else two tabs (Logic
  and Hull) in the same window. Today the bench needs a wiring view of at
  least 30 columns and a 24 to 30 column side panel; the hull plate needs
  about 36 and a piece palette about 24, so side by side from about 140x30,
  with one shared side panel for the selected part. The 100x30 recording
  size gets the tabs. The key to flip tabs must not clash with Tab (live
  bench in the arena).
- **A part that needs a body needs a piece.** Sensors, tracks, gyro and
  weapons: adding one on the bench puts the hull into placing, with the
  allowed spots shown and a suggested one that Enter accepts. Until placed
  the part is dashed on the bench and the rover will not run.
- **Placement is the mount.** Where the piece sits sets what the mount
  field sets today (nose, left, right, tail); later guns may fire from
  their piece and hits may land on pieces.
- **Logic parts live inside**, no piece needed; possibly on logic boards
  (a piece holding about ten), making the thirty-part limit physical and
  visible in a cutaway.
- **Linked selection**: selecting a part on one side lights its twin on the
  other; deleting a piece removes its part and that part's wires (asking
  first when wired).
- **Live runs light both**: wires on the bench, pieces on the hull (an eye
  when it sees, a barrel when it fires).
- **Decoration is hull only**, never read by the sim.
- **Lua and bot rovers** have no wiring, so their hull says what they
  carry: no radar piece, no `radar()`.

### The build drives the rover (David, 2026-11-28)

Today (`sim.rs`, step 2): acceleration is `(left + right) × THRUST`,
drag is fixed along and across, turning is `(left - right) × TURN_TRACKS +
gyro × TURN_GYRO` with a fixed response, there is no mass, and two rovers
in contact push apart equally. With pieces placed:

- **Mass**: each piece weighs something; acceleration divides by mass; in
  contact the push splits by mass (a heavy rover wins the Puck); pellets
  and slush shove a heavy rover less.
- **Inertia**: heavy pieces far from the centre slow the turn response.
- **Centre of mass off the centre line**: equal tracks pull towards the
  heavy side, so the wiring has to trim it (a gyro, or one track less): a
  lopsided build becomes a programming puzzle.
- **Track type**: treads grip and push; wheels are faster but slide
  sideways on ice (less side drag); skis glide and turn wide; legs are
  slow and steady.
- **Track spacing**: wide turns slower and runs steadier, narrow spins
  quickly.
- **Hull size** sets the collision disc: more room, bigger target.
- **Gun position**: a gun off the centre line kicks the rover round a
  little on each shot.

In the hull editor: a live readout (mass, top speed, time to 1 m/s, turn
rate, pull), the centre of mass marked on the plate, and a test pad to
drive the build without leaving. Calibrate so a plain symmetric Mule at
the reference mass drives exactly as today; if the built-in rovers'
automatic looks are symmetric and at that mass, most balance pins in
`sim.rs` hold, and the new play is in heavy and lopsided builds. Still
deterministic: the same fixed-step maths with more numbers in it.

Earlier in the day the roles were the other way round, below; the arena
lessons there (symmetric rounding, spreading glyphs, outline treads, the
barrel rule, paint under Braille) all still apply.

## The direction (David, 2026-11-28)

Two drawings of the same rover:

- **The editor: high definition and stationary.** The rover facing up in
  box glyphs, the look of `tools/looks/hybrid.py` at 0 degrees, on a large
  plate where pieces from the library are picked, placed and mirrored.
  Nothing rotates, so every glyph can be exactly what we want:

  ```
         ║
     ╟   ║   ╢
     ╠ ┌o─o┐ ╣
     ╟ │ ╬ │ ╢
     ╠ └─@─┘ ╣
     ╟       ╢
  ```

- **The arena: Braille, zoomed in, at every angle**, with the parts that
  matter (eyes, gun, radar, lobber) as glyphs embedded in the Braille.
  Never a change of style, so no pop while turning. Prototype
  `tools/looks/arena.py`, at 16 cells per metre (4x today), where a rover
  is about 11 cells across and 6 rows down:

  ```
   0°                90°                180°
           ║
     ⢀⣀⣀   ║   ⢀⣀⡀     ⡄⡄⡄⡄⡄⡄⢠⢠⢠⢠⢠      ⢀⣀⡀       ⣀⣀⡀
     ⢐⣺⣒⡏o⠉⠉⠉o⢹⢐⣗⡂     ⢏⣏⣏⣏⣏⣏⣹⣹⣹⣹⡹      ⢐⣺⣂⡏⠉⠉⠉⠉⠉⢹⣒⣗⡂
     ⢐⣺⣒⡇     ⢸⢐⣗⡂     ⢸        o⡇      ⢐⣺⣒⡇  @  ⢸⢒⣗⡂
     ⠠⢼⠤⡇  ╬  ⢸⠠⡧⠄     ⢸ @  ╬    ════   ⠠⢼⠤⡇  ╬  ⢸⠐⡗⠂
     ⠨⢽⠭⡇  @  ⢸⠨⡯⠅     ⢸        o⡇      ⠨⢽⠭⡇     ⢸⠨⡯⠅
     ⠨⢽⠭⣇⣀⣀⣀⣀⣀⣸⠨⡯⠅     ⣌⣍⣍⣍⣍⣩⣩⣩⣩⣹⣱      ⠨⢽⠭⣇o⣀⣀⣀o⣸⠨⡯⠅
     ⠈⠉⠉       ⠈⠉⠁     ⠃⠃⠃⠃⠃⠘⠘⠘⠘⠘⠘      ⠈⠉⠉   ║   ⠈⠉⠁
                                              ║
  ```

  Two rules learned the hard way: round positions symmetrically around
  the rover's centre cell (rounding down made 180 degrees differ from a
  half turn of 0), and when two part glyphs want one cell, move the
  second to the nearest free cell (at 90 degrees both eyes landed in one
  cell, since a row is twice as tall as a column is wide).

- **In-between angles** (`arena.py outline track`): treads as a thin
  Braille outline beside the hull read best at every angle (a centre line
  with cross ticks turned to mush at 30 and 45 degrees). Line glyphs exist
  only for 0, about 27 (`╱` runs corner to corner of a cell twice as tall
  as wide), 90 degrees and their mirrors, so a barrel is a glyph within 8
  degrees of those and a Braille line otherwise.
- **Decoration in three layers** (`deco.py`, look at it with
  `cat tools/looks/deco.ansi` in a true-colour terminal, or render it with
  `ansi2png.py`): paint in half blocks and quadrants at 2x2 per cell (hull
  colour, stripes, fins, lights, plates); Braille lines drawn in the
  foreground on top, the paint showing through as the cell's background
  (outline, treads, antenna, whiskers); part glyphs on top of both. Colour
  is what gives the arena rover mass: an outline alone is light, paint
  makes it a vehicle. At diagonals the paint becomes a quadrant staircase,
  which reads as pixel art.
- **Each library piece carries both**: its editor glyph, and its arena
  shape in metres plus whether its glyph is kept in the arena. The
  `.rover` file stores only which piece sits where.

## Parts that show the engineering

The look should come from what the rover is built to do. Ideas, from small
to big:

- **Every part has a body.** Treads along the sides, a barrel at its mount,
  a lobber turret on top, rangers as eyes at their mount, a radar dish or
  mast, bumpers as a Braille arc, whiskers that reach as far as their
  `reach` setting really does, a gauge as a small dial. Logic parts are
  inside the hull, shown only as a lit core or on the builder's cutaway.
- **Settings show.** A long-reach whisker is long; a lobber's range shows as
  barrel elevation; a ranger set far gets a longer lens.
- **Placement matters** (needs physics changes, every balance test reruns):
  mass per part, so a heavy rover accelerates and turns slower; centre of
  mass off centre makes it pull to one side (Captain Forever, Reassembly);
  guns fire from where they sit, so a tail gun covers a retreat; hits land
  on parts, so armour plates on one side matter.
- **Chassis.** Beyond the Mule: a light scout (small, few slots, fast), a
  hauler (big, many slots, slow), a pusher for the Puck. Size changes the
  collision disc, so a big rover is easier to hit.
- **Damage you can see.** CDDA's broken symbols: a hit part changes glyph
  (`║` to `╎`), loses its colour, or falls off as debris, and the rover's
  wiring loses that part's signal. Very readable in a terminal, and a new
  layer of play (redundant sensors).
- **Budget.** Parts cost credits earned in the league; the look of a rover
  shows its owner's choices and wealth (rusty salvage early, polished
  later).

## The rover alive in the arena

- **State on the part** (Nimbatus): a ranger's eye lights when it sees
  something, a bumper flashes on contact, the gun glows while reloading,
  the gauge dims with charge. The wiring becomes visible in the arena,
  which helps learning more than any HUD.
- **Animation**: treads cycle glyphs with speed (`═` `≡` or a moving dot),
  the radar dish turns (`─ ╲ │ ╱`), the lobber turret swings to its aim,
  a muzzle flash, recoil of one cell.
- **Tracks in the ice**: Braille tread marks as wide as the rover's treads,
  in place of today's dot trail.
- **Team identity**: custom paint must not hide whose rover is whose. Keep
  the trail and a thin outline or name tag in team colours; a marker on the
  view's edge points at an off-screen rover.

## What players make

- **Two layers, always apart**: the functional layer (parts, placed; the
  sim reads it) and the decoration layer (paint, glyphs, Braille lines,
  emblem, name plate; the sim never reads it). Tournaments stay fair, runs
  stay deterministic.
- **Choosing over drawing, where things rotate**: per-part glyph sets
  ("industrial" `[ ]`, "rounded" `( )`, "heavy" `▐ ▌`), colours per part,
  decorations from a kit, each with its angle glyphs (fin, antenna, light,
  stripe, spoiler, flag).
- **Drawing freely, where nothing rotates**: a deck plate shown in the
  builder and on cards; Braille lines drawn on the hull, which do rotate
  well since they are geometry (stripes, numbers, a shark mouth).
- **The editor**: a large top-down plate (the zoomed scale) with a cursor;
  a glyph palette; a Braille pen with sub-cell cursor; mirror mode across
  the centre line, odd width so a centre part sits on it (StarMade,
  Besiege); a live preview turning through every heading at real size;
  centre of mass shown if mass comes in (KSP); a test pad to drive it.
  Keyboard first, mouse welcome (Carnage Heart's lesson).
- **Join the bench and the hull**: the bench's logic boxes could be shown
  on the hull's deck in a cutaway, wires running physically from the
  ranger's eye to the board to the tracks. One rover, two views.
- **Auto-dress**: a look generated from the parts, so every rover looks
  like itself without the player touching anything; the editor is for
  people who want more.
- **Sharing**: everything lives in the `.rover` text file, so a rover is
  pasteable as text (Cosmoteer's lesson, without fragile hidden bits).

## Beyond the arena

- **Versus cards** before a battle: both rovers in close-up, names, parts
  listed; the obvious place for big art.
- **The garage** shows each rover in close-up, slowly turning.
- **League scenes**: each character's rover has a style (Hana's tidy
  symmetric builds, Oskar's salvage).
- **The preview `.cast`** and the hub page get a reason to show Icewire at
  its best.
- **A rover card file**: a close-up plus stats as text, for sharing
  outside the game.

## Costs and risks

- Glyphs snap to cells: movement steps a little at play zoom (Braille on
  top stays smooth).
- More zoom means more scrolling and the opponent off screen; needs an
  edge marker, perhaps auto-zoom out when rovers are far apart.
- Mass, placement and damage change physics: every balance pin in `sim.rs`
  and the lesson's captioned lap times must be rerun and retuned.
- Lua and bot rovers have no parts list today, so they need a look of their
  own (a declared parts list for looks, or the bare Mule).
- Sextants and octants are not safe everywhere; box drawing, half blocks,
  quadrants and Braille are.
- Replays must carry each rover's look.

## Questions that decide it

1. **Drawing**: glyph parts on a model (B), colour pixels (C), or the mix
   (B on C)? Level of detail by zoom?
2. **Physics**: looks only, or does placement change handling (mass,
   firing positions, hit locations, damage)?
3. **Chassis**: stay with the Mule, or several sizes?
4. **Creativity**: kits and choices only, or free drawing too (where it can
   live: deck plate, cards, Braille lines)?
5. **Bench and hull**: separate screens, or the cutaway that joins them?
6. **Damage**: should parts break and show it?

## Research notes (sources)

- CDDA: [JSON_INFO.md, Symbols and Variants](https://github.com/CleverRaven/Cataclysm-DDA/blob/master/doc/JSON/JSON_INFO.md); local `src/veh_type.cpp`, `src/vehicle.cpp` (`coord_translate`, `precalc_mounts`), `src/tileray.cpp`; diagonal gaps: [forum](https://discourse.cataclysmdda.org/t/diagonal-vehicle-fix/9984), [forum](https://discourse.cataclysmdda.org/t/idea-to-skew-vehicle-tiles-and-vehicle-local-coordinate-system/11050).
- Asciicker: [msokalski/asciicker](https://github.com/msokalski/asciicker) (`sprite.cpp`, `game.cpp`).
- Cogmind: [devlog "Robots"](https://www.moddb.com/news/robots), [Steam](https://store.steampowered.com/app/722730/cogmind/).
- notcurses blitters: [notcurses_visual(3)](https://man.archlinux.org/man/notcurses_visual.3.en).
- Nimbatus: [Game Developer](https://www.gamedeveloper.com/design/designing-the-procedurally-generated-space-sim-i-nimbatus-i-), [Drone Creator](https://stray-fawn-studio.itch.io/nimbatus-drone-creator).
- Besiege: [Wikipedia](https://en.wikipedia.org/wiki/Besiege_(video_game)), [v1.05 symmetry](https://www.moddb.com/news/new-build-surface-feature-update-v105), [v1.65 stress view](https://steamdb.info/patchnotes/16555361).
- Cosmoteer: [devlog 0.13.7](https://walternaterealities.itch.io/cosmoteer/devlog/28003/cosmoteer-0137-new-multiplayer-modes-ship-design-tools-and-balance-changes), [ships in images](https://blog.cosmoteer.net/2012/01/starwright-steganography.html).
- Captain Forever: [analysis](https://www.gamedeveloper.com/game-platforms/analysis-forever-fun---i-captain-forever-i-s-game-design-choices), [review](https://games.jayisgames.com/review/captain-forever.php).
- Reassembly: [review](https://www.softpedia.com/reviews/games/pc/Reassembly-Review-475180.shtml). Avorion: [wiki](https://avorion.fandom.com/wiki/Build?oldid=6179). Robocraft: [Steam](https://store.steampowered.com/app/301520).
- StarMade: [guide](https://starmade-community.github.io/StarMade-Guides/building/01-advanced-building/). KSP: [centre of lift](https://wiki.kerbalspaceprogram.com/wiki/Center_of_lift).
- Carnage Heart: [Wikipedia](https://en.wikipedia.org/wiki/Carnage_Heart), [MobyGames](https://www.mobygames.com/game/3703/).
- Unicode: [sextants chart](https://www.unicode.org/charts/PDF/U1FB00.pdf), [octants chart](https://www.unicode.org/charts/PDF/U1CC00.pdf).
- Terminals: [kitty changelog](https://github.com/kovidgoyal/kitty/blob/master/docs/changelog.rst), [WezTerm changelog](https://github.com/wezterm/wezterm/blob/main/docs/changelog.md), [foot changelog](https://codeberg.org/dnkl/foot/src/branch/master/CHANGELOG.md), [Alacritty changelog](https://github.com/alacritty/alacritty/blob/master/CHANGELOG.md), [Ghostty sprite source](https://github.com/ghostty-org/ghostty/tree/main/src/font/sprite/draw), [arewelegacycomputingyet.com](https://arewelegacycomputingyet.com), [Konsole bug 502208](https://bugs.kde.org/show_bug.cgi?id=502208), [Windows Terminal BuiltinGlyphs.h](https://github.com/microsoft/terminal/blob/main/src/renderer/atlas/BuiltinGlyphs.h), [Cascadia Code 2404.23](https://devblogs.microsoft.com/commandline/cascadia-code-2404-23/), [iTerm2 source](https://github.com/gnachman/iTerm2/blob/master/sources/Drawing/iTermBoxDrawingBezierCurveFactory.m).
