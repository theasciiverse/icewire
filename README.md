<p align="center"><a href="https://asciiverse.sh"><img src="https://asciiverse.sh/img/logo.png" alt="Asciiverse: where text comes alive" width="396"></a></p>

> Part of [Asciiverse](https://asciiverse.sh), a free collection of over 400 terminal games and programs, old and new, installed and launched by one small client, [av](https://asciiverse.sh/get-av.html). To play this one: `av install icewire`

# Icewire

**Nobody on Conamara Station is supposed to be racing the work rovers.
Everybody is.**

Under the ice of Europa, with Jupiter filling the long window on the upper
deck, the night shift has a league. You get a Mule: a squat ice-crawler
with two drive tracks, a gyro, eight sensor slots, two weapon mounts and a
logic board. You do not drive it. You wire it. Sensors feel the world, logic decides, the tracks
move, and then you let go and watch what you built try its best.

Every part is a box on the bench, drawn in line characters, and every wire
finds its own way round them. Press Tab while your rover runs and the bench
lights up: each wire glows with the signal running through it, so you can
see the moment the ranger's number drops under 3 and the compare flips on
and the tracks ease off for the corner. The arena is top-down in Braille,
with your rover's sensor beams and trail drawn as it slides across the ice.

## The night league

On your first night, Ines, who runs the league from a paper notebook,
pushes a rover into your hands. Seven nights later you are under the dome
at midnight, facing a matte black rover nobody will admit to wiring. In
between: Hana and her stopwatch, Oskar who is always faster, Sami and the
meltwater, and Ruben from comms, who fights in the boiler room and sends
his daughter forty-minute messages about it. Each night is a scene, a
challenge and what came after. Free play opens every
challenge at once.

- **Ring Hall Run.** One lap of the lower deck, past the laundry and the
  pump columns, eight checkpoints in order. Homer, the rover waiting in
  your garage, can do it at a steady trot. Hana from hydroponics keeps the
  stopwatch and knows how much faster it can go. The ice is slippery:
  full power slides you into the walls.
- **The Cold Stores.** Aisles of frozen seed racks that all look alike,
  and one hatch out. Your compass knows exactly where the hatch is. It
  knows nothing about the shelves in between.
- **The Puck.** A circle scraped on the pump room floor, a bucket of
  meltwater to make it slick, and Tumbler, Sami's rover, which has never
  been pushed out by a newcomer.
- **Sparks in the Boiler Room.** The first battle, among the pipes,
  against Sprocket: it wanders, and it fires when you cross its nose.
- **The Long Window.** Hana's second course, the whole length of the
  window with Jupiter turning beyond it, and a hairpin round the stores
  lift.
- **Laundry Night.** Kettle keeps its distance, faces you and keeps
  firing. It lobs when you are far.
- **Lights Out in the Dome.** Nightjar presses in when you are weak and
  backs away when it is.

Then the notebook is yours, the director lends you a crawler, and the
second season is run **out on the ice**, six nights under Jupiter where the
ground changes underfoot:

- **The Landing Field.** Round a parked shuttle, with drifts of vent snow
  across every straight line.
- **The Mirror.** A lake of frozen meltwater, and at last Oskar's rover,
  Blixt, on the same course at the same time as you. First one home wins.
- **The Ridge.** A maze of broken ice and rubble, with a relay box to
  fetch from the far side.
- **The Plug.** The Puck again, on glaze, against Walrus, which is as wide
  as a door.
- **The Dish Farm.** Ruben's Echo, wired by his daughter, among the
  antennas.
- **The Long Way Home.** Over every kind of ground against Marmande, the
  rover Hana never said she had.

Snow is slow for whatever sinks in: skis and hover skirts glide over it,
track pods nearly do. On glaze tracks slip and slide on; studded wheels
bite. Rough ice stops skis, skirts and wheels, and legs step over it.
No running gear is best everywhere, and the hull's side panel shows how
fast yours goes on each.

In a battle every rover starts with 100 charge; a pellet takes 5, a ball
of slush 15, and a rover at 0 stalls where it stands. Each challenge gives
a star for finishing or winning and two more for beating the times on the
wall, or in a battle for the charge you still have. Every star is in
reach with the parts you have; the third ones take some thought.

## The parts

- **Sensors:** a bumper that feels a touch, a whisker that feels what is
  near, a ranger that measures how far it is to the first thing ahead, a
  compass that knows your heading, or the bearing and distance to the
  challenge's beacon, a radar that finds the nearest rover through walls,
  a gauge that reads your own charge, and a sounder that hears whether the
  ground ahead is snow, glaze or rough.
- **Logic:** AND, OR, NOT, compare, timer, toggle, counter, memory and a
  number. Signals are numbers, 0 is off and anything else is on. AND
  passes its second input along while the first is on, so it doubles as a
  gate.
- **Drive:** left track, right track (each with forward and back inputs)
  and the gyro (right and left).
- **Weapons:** a pellet gun that fires frozen pellets straight off the
  nose, and a lobber that throws slush over walls to whatever range you
  wire into it.

The parts library (P on the bench) has the whole story of each.

## Playing

New to wiring? *Watch and learn* on the title screen first: Ines wires a
rover on the real bench in front of you, key by key, and runs it round
Ring Hall three times, each time a little cleverer, from sitting still to
three stars. A caption says what each step does and why, and shows every
key as it is pressed. Space pauses, the right arrow skips ahead, the left
arrow goes back a step, Esc leaves, and at the end Enter keeps the rover,
First Light, in your garage. Nothing is saved while it plays.

From the title, *The league* starts the season: read the night's scene,
press Enter for the bench, R to run, Tab to watch the wiring live, Esc to
stop and rewire. *Wire a rover* goes straight to the bench, and *Free
play* opens every challenge.

| Key | On the bench |
|---|---|
| arrows, hjkl | move the cursor (Shift: faster) |
| Tab, Shift-Tab | jump from part to part |
| a, Enter | add a part |
| Enter, e | set a part's mount, mode or value (arrows, or type a number) |
| w | wire from the part under the cursor, then Enter on the part it feeds |
| m | move a part |
| A | arrange: every part in columns by signal flow, as few crossing wires as it can (u undoes) |
| x, Delete | remove the part or wire under the cursor |
| u | undo |
| r, F5 | run |
| c | next challenge |
| L | compile the wiring to a Lua rover |
| n, g, p, ? | rename, garage, parts library, help |
| b | the hull, and back |

The mouse works too: drag a part, click its output to start a wire,
right-click to remove.

### The hull

Every rover has a body, built from pieces and seen from above: treads
with road wheels, the Mule's plate, a turret with its barrel, eyes for the
rangers, a radar dish, whiskers, bumpers, and decoration (lights, fins, a
spoiler, a beacon, hatches, a pennant). Every sensor, track, gyro and
weapon has a piece, and where a sensor sits is where it looks. The hull
has a tab of its own beside the wiring (`b` flips, or click the tabs), and
the plate is drawn twice as big when the terminal has room for it (about
130x52; `z` switches). A rover's hull is made from its parts until you
change it; then it is yours, and a part you add asks to be placed.

Every piece comes from the station's stores and has a price, and every
challenge has a budget, shown in the header: a rover over budget does not
run. The stores start with the Mule and the basics, and a crate from
Earth comes in after each league night won (wheels, the Skiff, skis,
track pods, armour, the Hauler, hover skirts, walker and spider legs,
studded wheels, more decoration). Armour plate takes a quarter off every
hit on the side it covers; ballast is dead weight, for not being shoved.

| Key | In the hull |
|---|---|
| arrows, hjkl | move the cursor |
| a | the stores: every piece with its price and weight, shelf by shelf (Tab the next shelf); Enter takes it: a body for a waiting part, a chassis, a body swapped in for the ones you have, or armour and decoration into hand |
| Enter | pick up a piece, and put it down |
| m, M | mirror it; a mirrored copy on the other side |
| v | swap a part's body for another of the same kind |
| c | the chassis: Mule, Skiff (narrow, light, quick to turn, small to hit, short of room, slowed most by heavy kit) or Hauler (wide, heavy, hard to shove, carries heavy kit best, easy to hit) |
| x | take a piece off |
| z | the plate twice as big, or all at once |
| p | paint: Space brush, Enter dab, f fill, s a scheme (stripes, band, checker, camouflage), [ ] color, i pick a color |
| g | draw by hand: type a name, a number or art on the plate; Tab and Enter for glyphs hard to type |
| b | the Wiring tab |

The build drives the rover. The running gear, the turret, the mortar,
radar dishes, bumpers, armour and ballast have weight: a heavy rover is
slow off the mark and hard to shove. Wheels are quicker but slide on the
ice; studded wheels hold it better and are slower; skis glide far and turn wide; track pods grip nearly like treads and
are a little quicker; walker legs never slide and push harder but walk
slowly; spider legs are the slowest, grippiest and strongest pushers of
all; hover skirts are the fastest flat out, but hardly grip and drift on
round corners. Weight off the middle pulls the rover to that side, tracks set wide
turn slower, and a turret off centre kicks it round
with every shot. Chips, eyes, whiskers, logic and decoration weigh
nothing. The side panel shows mass, top speed, spin and grip as you
build, and marks the centre of mass on the plate.

The arena draws the same rover small, at any angle: the paint, the treads,
the outline in your color, lights front and back, and the turret, eyes,
radar and mortar as letters of their own. `icewire --look ROVER` prints a
rover's hull.

| Key | In the arena |
|---|---|
| Space | pause |
| . | one tick at a time |
| f, - | faster, slower (up to eight times) |
| Tab | the live bench |
| z | zoom out: close up, half way, the whole arena, and round |
| r | run again |
| Esc | stop and rewire |

## When the wiring grows up: Lua

Press **L** on any wired rover and Icewire writes its wiring out as Lua: a
new rover beside the old one, a line or two per part, in the order the
wiring runs, driving exactly as the wiring did. Read it, then make it
yours. **e** opens the script in your editor (`$VISUAL` or `$EDITOR`, else
nano, vi or Notepad); save, close, and you are back on the bench with the
script checked. **r** runs it, and **Tab** during the run shows the script
beside whatever it `print`s.

Or start from nothing: **l** in the garage makes a rover in plain Lua.

```lua
-- Icewire rover: Scribbler
function tick()
  -- turn toward the beacon, ease off when a wall is close
  gyro(clamp(compass("bearing") / 30))
  local speed = clamp(ranger("nose") / 3, 0.3, 1.0)
  tracks(speed, speed)
end
```

Icewire calls `tick()` sixty times a second. A script reads
`bumper(side)`, `whisker(side, reach)`, `ranger(side)`,
`compass("heading" | "bearing" | "distance")`, `radar("bearing" |
"distance")`, `ground("any" | "snow" | "glaze" | "rough", ahead)`,
`gauge()` and `time()`, and sets `tracks(left, right)` and
`gyro(spin)` (each -1 to 1), `fire()` and `lob(meters)`; `loaded("pellet"
| "lobber")` says what is ready. Scripts run sandboxed in Lua 5.4: math,
string, table and utf8, nothing that touches files or the system, and at
most 50,000 instructions a tick. A tick over budget drives nothing, and
the run goes on.

A Lua rover has a hull as well (`b` on its bench), kept as comment lines
at the end of its script. Once it has a hull of its own, the script may
use only what the hull carries: `radar()` wants a radar dish on it,
`fire()` a turret.

## Bots: any language at all

When Lua is not enough, or you would rather write in something else, a
rover can be driven by any program at all. Icewire starts it, writes the
rover's readings to its standard input sixty times a second, and reads
its commands from its standard output:

```
tick 120                                   tracks 0.8 0.8
ranger nose 3.2 right 0.8 tail 8 left 0.6  gyro -0.2
compass heading 90 bearing -12.5 ...       fire
radar bearing 33 distance 5.1              end
charge 100
...
end
```

[PROTOCOL.md](PROTOCOL.md) has every line; it is versioned, and the first
line each way says which version is spoken. Two bots come in `examples/`:
**Shellby**, in plain POSIX shell with nothing but builtins, and
**Dodger**, in Python, which weaves, lobs from range and backs off when it
is hurt, and beats Sprocket and Kettle. **B** in the garage makes a bot
rover from Dodger; on its bench, **e** edits its command, and during a run
anything the bot writes to standard error shows beside the arena.

Bots are kept honest: every bot hears a tick before any answer is read,
and every rover moves together after. A bot has 100 ms to answer; a late
answer is skipped, and a bot that stays silent for half a second, ends,
or stops reading is out, its rover standing still. When the run ends,
Icewire stops the bot and anything it started.

### Tournaments

```
icewire --tournament dodger shellby kettle nightjar
icewire --tournament --challenge dome "python3 my_bot.py" my-rover.lua sprocket
```

Rovers of every kind (built-in names, `.rover`, `.lua` and `.bot` files,
or a quoted command line) fight every other rover twice, once from each
side, with nobody watching, as fast as the bots can answer. The standings
come out at the end, and every match is saved as a replay in the state
folder's `replays/`:

```
icewire --replay ~/.local/state/icewire/replays/tournament-.../match-03-dodger-vs-kettle.replay
```

## Rovers are text

Every rover is a plain text file in `$XDG_STATE_HOME/icewire/rovers/`
(`~/.local/state/icewire/rovers/` on most systems), saved as you work: a
`.rover` file for a wired rover, a `.lua` file for a Lua one, a `.bot`
file for a bot.
Copy one to a friend, or open it in an editor:

```
icewire rover 1
name Homer
part 1 compass at 4 3 mode bearing
part 2 number at 4 10 value 1
part 3 track-left at 34 2 value 60
part 4 track-right at 34 8 value 60
part 5 gyro at 34 14 value 2
wire 2 to 3 fwd
wire 2 to 4 fwd
wire 1 to 5 right
```

A rover whose body you have built is saved as `icewire rover 2`, its
hull as more lines of the same file:

```
paint blue 8 6 30 20
mark 17 13 7 white
piece hull at 8 6
piece tread at 3 5 part 3
piece tread at 31 5 mirror part 4
piece eye at 10 7 part 6
piece fin at 8 20
```

The same folder holds `records.txt` (your best results), `league.txt`
(how far into the season you are), `settings.txt` and `session.log`. The arena runs at a fixed 60 ticks a second with its
own arithmetic, so the same rover always does exactly the same run, on
any machine.

## Options

```
icewire                      the title screen
icewire --challenge puck     straight to the bench with a challenge picked
icewire --learn              watch and learn: a rover wired step by step
icewire --demo               a short tour; nothing is saved
icewire --tournament ...     rovers and bots fight headless (--help for more)
icewire --replay FILE        watch a saved match
icewire --look ROVER         print a rover's hull: a rover file or a built-in name
```

## Building

Rust 2024 (1.85 or newer) and a C compiler, for the Lua that is built
into the binary:

```
cargo build --release
cargo test
```

The session log level comes from `ICEWIRE_LOG` (default `info`;
`debug` logs every key and a snapshot each second).

## License

MIT. Made for Asciiverse by David Sandquist, 2026, with Ratatui.
