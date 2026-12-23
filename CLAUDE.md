# Icewire

Asciiverse robot programming game. Rust + Ratatui + Drawille.
Spiritual successor to MindRover: The Europa Project (CogniToy, 1999).
Originally ported to Linux by Loki Software.

**Naming note:** Previously "RoverMind (working title)." Renamed to Icewire:
one word doing double duty across both halves of the concept: the Europa
ice-moon setting, and the visual wiring/circuit interface at the heart of the
gameplay. The original title MindRover is the ideal but belongs to CogniToy;
Icewire sidesteps that entirely rather than reworking a near-collision.

## The original game

MindRover: The Europa Project, CogniToy, 1999.
- Assemble robots from stock components (sensors, weapons, thrusters, engines)
- Program robot behaviour via a visual wiring interface, node graph style,
  more like circuit construction than traditional programming
- Compete in races, battles, and maze challenges
- Set on Europa, a moon of Jupiter: researchers hacking work rovers for
  unofficial underground robot combat leagues
- Add-on allowed control of real Lego Mindstorms robots via same interface
- Ported to Linux by Loki Software, to Mac by MacPlay

## Why a TUI version is compelling

The core mechanic (visual wiring of robot behaviour) is actually more legible
in a terminal than it sounds.

The wiring interface is a node graph. Node graphs render beautifully in
box-drawing characters: each component a labelled box, connections as
line-drawing characters between them, signal flow visible as directional arrows.
The terminal is arguably a more honest medium for this kind of logical wiring
than a 3D graphical interface; the abstraction is cleaner, the logic more visible.

The arena (top-down view, robots competing) is Braille sub-pixel rendering
for the robots themselves, physics simulation underneath, Ratatui for the
competition HUD and event feed.

## The Europa setting

Scientists on an ice moon of Jupiter, reprogramming work rovers for underground
illegal robot combat leagues in the habitat hallways. Jupiter constantly on the
horizon. Homesickness and obsession in equal measure.

That is a story, not just a game premise. The setting deserves full development:
the social world of the Europa research station, the different factions of
rover enthusiasts, the escalating stakes of the underground league. ASCII cinema
companion pieces are possible here.

## Rendering approach

**Wiring interface:**
- Box-drawing characters for component boxes: clean, readable, functional
- Line-drawing characters for connections between components
- Signal state visualised as colour on active connections (true colour terminals)
- Component properties as inline text fields
- The whole interface navigable by keyboard; no mouse required, though mouse
  support (as in Rusty Pinball) would be valuable here

**Arena:**
- Top-down view, Braille sub-pixel rendering for rover sprites and movement
- Physics simulation for movement, collisions, weapon impacts
- Braille particle effects for weapon fire, impacts, explosions
- Ratatui for competition HUD: health bars, score, event feed, timer

**Component library screen:**
- Ratatui grid layout, category browsing, component statistics
- Clean information display; this is where the terminal aesthetic shines

## The Lua connection

The wiring interface IS a visual programming language. In the Asciiverse TUI
version the wiring interface could optionally expose the underlying logic as
Lua: advanced players graduate from visual wiring to scripting the same
behaviour directly. The visual wiring generates Lua that can be inspected,
modified, and shared. This makes Icewire one of the most natural entry
points into the Asciiverse Lua scripting layer.

A player who started with visual wiring and graduated to Lua scripting has
learned to program without it ever feeling like a programming tutorial.
That is genuinely valuable and genuinely rare in game design.

This could also become a genuinely strong educational programming tool in its
own right. Most programming-education games are either too abstract (moving
blocks on grids that don't feel like real programming) or too steep (bare text
editor, figure it out). Icewire's wiring interface is real logic (sensors
feeding conditionals feeding actuators, signal flow, state management), but
it feels like building a machine rather than writing code. Understanding
arrives through tinkering, not instruction.

## The open bot port

Besides wired rovers and Lua, Icewire is meant to be playable by programs:

- **An open bot port next to the wiring.** A rover can be driven by any
  outside program: Icewire writes the rover's sensor readings as plain
  text lines each tick and reads actuator commands back, over
  stdin/stdout of a child process (the default) or a local socket. Any
  language can enter a rover in the league.
- **A documented, versioned, line-based protocol**, with a header line
  that names the protocol version, so old bots keep working.
- **Simultaneous resolution** for tournament mode: every rover's commands
  for a tick are applied together, so no bot gains by being faster.
- **Bot-vs-bot tournaments** run headless (`icewire --tournament`), with
  replays saved, as the natural endgame for players who outgrow the
  wiring.

## Status

0.8.0, out on the ice, built 2026-12-23: ground that differs (`chassis::Ground`:
snow, glaze, rough), a sounder to hear it ahead, races against another
rover, studded wheels, and a second season of six nights with four new
rivals (Blixt, Walrus, Echo, Marmande).
Before it, 0.7.0, the stores, built 2026-11-29: the hull in its own tab at every size
and drawn twice as big, a stock of pieces with prices, a budget per
challenge, crates from Earth as the league goes on, armour and ballast, and
running gear beyond treads, wheels and skis: track pods, walker legs,
spider legs, hover skirts (`chassis::PODS`, `LEGS`, `SPIDER`, `HOVER`;
on hover skirts plain Homer gets two stars in Ring Hall, the price of
being fastest flat out).
Before it, 0.6.0, rovers built from pieces, built 2026-11-28 (design in `LOOKS.md`):
a hull editor beside the bench, the arena drawn from the pieces, and the
build driving the rover; after 0.1.0 (the bench and the arena), 0.2.0
(the league), 0.3.0 (Lua), 0.4.0 (the open bot port) and 0.5.0 (watch and
learn). 1.0.0 waits on David playing it
(see `ROADMAP.md` for what each version brings, `README.md` for play).
Conceived 2026-07-02, scout camp. Renamed from RoverMind to Icewire, 2026-07-08.

2026-11-23: assigned to rover as an original game (job 6 in
`ASSIGNMENTS-2026-11-23.md`), with the open bot port above added.
Icewire uses no MindRover name, text, art, component names or levels, so
it does not wait on the CogniToy rights research; that research matters
only if we ever want the MindRover name or content itself.

## Code (0.8.0)

Rust 2024 + Ratatui 0.30, `log`, `env_logger`, and `mlua` with Lua 5.4
vendored (built from source by `cc`, so no system Lua), `libc` on Unix
(to kill a bot's process group). Modules: `parts` (the twenty-one parts), `design` (a rover's
parts and wires, its text format, the built-in rovers Homer, Tumbler,
Sprocket, Kettle, Nightjar, Comet and Sleet, and the second season's
Blixt, Walrus, Echo and Marmande, whose bodies `dress_rivals` prints), `brain` (evaluates the wiring each tick, sources first, loops read
last tick), `sim` (tile arena, disc rovers, 60 Hz fixed-step physics,
sensors, the rules), `geom` (our own sin, cos, atan2, so runs are bit for
bit the same everywhere), `route` (A* wire routing on the bench),
`hull` (the rover's body: the piece library, each piece a stamp of glyphs
facing up with its twin made by mirroring, pieces placed on a 39x26 plate
plus paint, the `piece`/`paint` lines of an `icewire rover 2` file, and
`Hull::auto`, a symmetric body made from the parts for rovers without one;
three chassis (Mule, Skiff, Hauler: `CHASSIS_KINDS`, a chassis is its
base piece, with its own radius, mass and track spots; placement spots
are worked out from the base's edges and give the Mule exactly the spots
it always had); hand-drawn marks; paint schemes;
`icewire --look` prints it; design in `LOOKS.md`), `build` (the hull editor: a tab of its own beside the wiring at every
size since 0.7.0, b or a click flips; the plate drawn 2x2 per cell when
it fits, `hull::magnify`, z switches; pick, place, mirror, swap, paint;
a body's side is its part's mount; parts added to a built hull ask to be
placed, and a part without a body stops the run; a opens the stores),
`stock` (the stores: every piece's price, the crate from Earth that
brings it, one after each of the first six league nights won, going by
`App::won`, and a line on what it does; each challenge has a `budget`,
and a rover over it does not run; `built_in_rovers_fit_their_budgets`
checks every built-in rover fits the challenges it is meant for, so
rerun it after changing a price, a budget or a built-in rover), `chassis` (how the build drives: mass, inertia, centre of mass, the two
tracks' kinds and levers, gun offsets, as factors against the reference
build, a plain Mule, where every factor is exactly 1 so such rovers drive
bit for bit as before; `Footing`, how each track does on each `Ground`,
all ones on plain ice; chips, eyes, whiskers, logic and decoration weigh
nothing; armour on a side takes a quarter off each hit there, `chassis::armoured`), `challenge` (the thirteen challenges, `outside` for the second season's; map letters: `:` snow, `=` glaze, `^` rough, `a` to `i` checkpoints on glaze; their par times or, in battles,
charge to keep), `campaign` (the league's two seasons, thirteen nights, and their
scenes, progress in `league.txt`), `store` (state
folder; `None` in tests), `app` (screens and keys), `ui` (drawing),
`lua` (the sandboxed Lua brain, its host API, the compiler from wiring
to Lua), `main` (loop, session log, editor hand-off, `--demo` tour).
`bot` (bot processes on the line protocol of `PROTOCOL.md`: reader
threads, bounded queues, per-tick deadline, process groups killed and
reaped on drop), `replay` (text replays of states, and their playback),
`tournament` (`--tournament`), `arrange` (A on the bench: the layered layout by signal flow; its tests check no overlaps, every wire routed, no crossings on a scattered Comet), `lesson` (Watch and learn, `--learn`: a scripted lesson that types real keys into the game, with captions; its test plays it through and checks every lap time and star the captions state, so rerun it after any physics or bench change). `lua::tests` prove compiled Lua runs bit
for bit like the wiring; keep `compile` in step with `brain` whenever a
part changes. Bot process tests are Unix-only and clean up every child;
keep it that way. The protocol is ours.

Balance is pinned by tests in `sim.rs`: Homer finishes Ring Hall with one
star, raw power gets two, a gated or ranger-paced rover three; a
right-hand wall follower gets three in the Cold Stores; Homer loses the
Puck and a full-power homer wins it with three; the Long Window has the
same ladder as Ring Hall; in battles a plain gunner beats only Sprocket, a
gunner with a lobber beats Kettle but not Nightjar, and a tuned fighter
gets three stars in all three (its settings differ per arena since 0.6.0
made the turret and mortar weigh; `CH=<challenge> cargo test --release
search_fighter -- --ignored --nocapture` lists three-star settings).
Outside, `the_ladder_outside` pins which gear and power win what; `outside_table`,
`search_outside` and `maze_candidates` (all ignored, `-- --ignored --nocapture`) measure
after tuning a `Footing`, a map or a rival: no running gear may be best on every course.
Armour is measured, not pinned: `cargo test --release armour_table -- --ignored --nocapture` (one nose plate lets the gunner with a lobber beat Nightjar, two weigh too much in the laundry). Rerun them after any physics change; `chassis` tests check a plain Mule
is exactly the reference build. Ignored tables measure the build's
choices with the same wiring (`cargo test --release chassis_table` and
`tracks_table`, each `-- --ignored --nocapture`); rerun them after tuning
a chassis or a track kind, so none becomes a free gain. The hull editor
has a seeded fuzz test (`FUZZ_STEPS=20000 cargo test --release
random_keys` for a long run), and `main.rs` plays the demo tour headless
and checks it ends on Sleet Lua. Snapshot tests render screens for eyes:
`ICEWIRE_SNAP=<dir> cargo test -- --ignored arena_snapshots hull_snapshots outside_snapshots`,
then `tools/looks/ansi2png.py` on the `.ansi` files. `cargo test trace_maze -- --ignored --nocapture` with
`ROVER=<file>` and `CH=<challenge>` prints a run's trace for tuning.

Never use MindRover's or CogniToy's names, text, component names, art or
levels in the game, its pages or its commits; mechanics only.
