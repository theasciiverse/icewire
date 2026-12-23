//! A rover's wiring: its parts, where they sit on the bench, and the wires
//! between them. Saved as a plain text file anyone can read and edit.

use crate::hull::Hull;
use crate::parts::{self, BOX_H, BOX_W, Category, Kind, Mount};

pub const BENCH_W: i32 = 150;
pub const BENCH_H: i32 = 60;
pub const FORMAT: &str = "icewire rover 1";
/// The format line of a rover file that carries its hull.
pub const FORMAT_HULL: &str = "icewire rover 2";
/// The first line of a Lua rover file.
pub const LUA_HEADER: &str = "-- Icewire rover:";
/// How a Lua rover's file carries its hull: comment lines at the end.
pub const LUA_HULL: &str = "-- hull: ";
/// The format line of a bot rover file.
pub const BOT_FORMAT: &str = "icewire bot 1";

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub id: u32,
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub mount: Mount,
    pub mode: usize,
    pub value: f64,
}

impl Part {
    pub fn new(id: u32, kind: Kind, x: i32, y: i32) -> Part {
        Part { id, kind, x, y, mount: kind.default_mount(), mode: 0, value: kind.value().map(|v| v.default).unwrap_or(0.0) }
    }

    /// The cell just right of the output port, where its wires start.
    pub fn out_cell(&self) -> (i32, i32) {
        (self.x + BOX_W, self.y + 1)
    }

    /// The cell just left of input port `port`, where a wire ends.
    pub fn in_cell(&self, port: usize) -> (i32, i32) {
        (self.x - 1, self.y + 1 + port as i32)
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + BOX_W && y >= self.y && y < self.y + BOX_H
    }

    /// The settings in a few characters, for the box.
    pub fn label(&self, b_wired: bool) -> String {
        let val = || parts::fmt_num(self.value);
        match self.kind {
            Kind::Bumper | Kind::Ranger => self.mount.name().to_string(),
            Kind::Whisker => format!("{} {}m", self.mount.name(), val()),
            Kind::Compass => parts::COMPASS_MODES[self.mode].to_string(),
            Kind::Radar => parts::RADAR_MODES[self.mode].to_string(),
            Kind::Gauge => "charge".to_string(),
            Kind::Sounder => format!("{} {}m", parts::SOUNDER_MODES[self.mode], val()),
            Kind::Lobber => {
                if b_wired { "aimed".to_string() } else { format!("{}m", val()) }
            }
            Kind::Compare => {
                let op = parts::COMPARE_MODES[self.mode];
                if b_wired { format!("{op} b") } else { format!("{op} {}", val()) }
            }
            Kind::Timer => format!("{}s", val()),
            Kind::Number => val(),
            Kind::TrackLeft | Kind::TrackRight | Kind::Gyro => format!("x{}%", val()),
            _ => String::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wire {
    pub from: u32,
    pub to: u32,
    pub port: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    pub name: String,
    pub parts: Vec<Part>,
    pub wires: Vec<Wire>,
    /// A Lua rover's script; then the parts and wires are empty.
    pub lua: Option<String>,
    /// A bot rover: an outside program on the line protocol.
    pub bot: Option<BotSpec>,
    /// Its body as built; None means made from its parts (`look`).
    pub hull: Option<Hull>,
}

/// How to start a bot: its command line, and the folder it starts in.
#[derive(Clone, Debug, PartialEq)]
pub struct BotSpec {
    pub command: String,
    pub dir: Option<std::path::PathBuf>,
}

impl Design {
    /// A bare Mule: just its drive, waiting for wiring.
    pub fn blank(name: &str) -> Design {
        let mut d = Design { name: name.to_string(), parts: Vec::new(), wires: Vec::new(), lua: None, bot: None, hull: None };
        let _ = d.add(Kind::TrackLeft, 60, 2);
        let _ = d.add(Kind::TrackRight, 60, 8);
        let _ = d.add(Kind::Gyro, 60, 14);
        d
    }

    /// A Lua rover from its script. Its name comes from a first line like
    /// `-- Icewire rover: Sleet`, else from `fallback`.
    pub fn from_lua(script: &str, fallback: &str) -> Design {
        let name = script.lines().next().and_then(|l| l.strip_prefix(LUA_HEADER)).map(|n| clean_name(n.trim())).unwrap_or_else(|| clean_name(fallback));
        // the hull rides along as comment lines at the end, which Lua ignores
        let mut hull: Option<Hull> = None;
        let mut body = String::new();
        for line in script.split_inclusive('\n') {
            if let Some(rest) = line.trim_end().strip_prefix(LUA_HULL) {
                let w: Vec<&str> = rest.split_whitespace().collect();
                if hull.get_or_insert_with(Hull::default).read_line(&w).is_ok() {
                    continue;
                }
            }
            body.push_str(line);
        }
        let body = body.trim_end_matches('\n').to_string() + if script.ends_with('\n') { "\n" } else { "" };
        Design { name, parts: Vec::new(), wires: Vec::new(), lua: Some(body), bot: None, hull }
    }

    /// A bot rover from its name and how to start it.
    pub fn with_bot(name: &str, spec: BotSpec) -> Design {
        Design { name: name.to_string(), parts: Vec::new(), wires: Vec::new(), lua: None, bot: Some(spec), hull: None }
    }

    /// Its body: the hull as built, or one made from its parts.
    pub fn look(&self) -> Hull {
        self.hull.clone().unwrap_or_else(|| Hull::auto(self))
    }

    /// A bot rover from its `.bot` file; `dir` is where its command runs.
    pub fn from_bot(text: &str, fallback: &str, dir: Option<std::path::PathBuf>) -> Result<Design, String> {
        let mut name = clean_name(fallback);
        let mut command = None;
        let mut hull: Option<Hull> = None;
        let mut header = false;
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with("icewire bot") {
                if line != BOT_FORMAT {
                    return Err(format!("line {}: made by a newer Icewire", n + 1));
                }
                header = true;
            } else if let Some(v) = line.strip_prefix("name ") {
                name = clean_name(v);
            } else if let Some(v) = line.strip_prefix("run ") {
                command = Some(v.trim().to_string());
            } else if line.starts_with("piece ") || line.starts_with("paint ") || line.starts_with("mark ") {
                let w: Vec<&str> = line.split_whitespace().collect();
                hull.get_or_insert_with(Hull::default).read_line(&w).map_err(|e| format!("line {}: {e}", n + 1))?;
            } else {
                return Err(format!("line {}: unknown line {line:?}", n + 1));
            }
        }
        if !header {
            return Err(format!("not a bot file (no \"{BOT_FORMAT}\" line)"));
        }
        let command = command.filter(|c| !c.is_empty()).ok_or("no \"run\" line saying how to start the bot")?;
        let mut d = Design::with_bot(&name, BotSpec { command, dir });
        d.hull = hull;
        Ok(d)
    }

    /// A bot rover's file.
    pub fn bot_text(&self) -> Option<String> {
        let b = self.bot.as_ref()?;
        let mut s = format!("# An Icewire bot: a program that drives a rover over the line\n# protocol in PROTOCOL.md. The command runs in this folder.\n{BOT_FORMAT}\nname {}\nrun {}\n", self.name, b.command);
        for line in self.hull.iter().flat_map(|h| h.to_lines()) {
            s.push_str(&line);
            s.push('\n');
        }
        Some(s)
    }

    /// The script with its first line naming the rover.
    pub fn lua_text(&self) -> Option<String> {
        let s = self.lua.as_ref()?;
        let body = if s.starts_with(LUA_HEADER) { s.split_once('\n').map(|x| x.1).unwrap_or("") } else { s.as_str() };
        let mut out = format!("{LUA_HEADER} {}\n{body}", self.name);
        if let Some(h) = &self.hull {
            if !out.ends_with('\n') {
                out.push('\n');
            }
            for line in h.to_lines() {
                out.push_str(LUA_HULL);
                out.push_str(&line);
                out.push('\n');
            }
        }
        Some(out)
    }

    pub fn part(&self, id: u32) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }

    pub fn part_mut(&mut self, id: u32) -> Option<&mut Part> {
        self.parts.iter_mut().find(|p| p.id == id)
    }

    pub fn part_at(&self, x: i32, y: i32) -> Option<u32> {
        self.parts.iter().find(|p| p.contains(x, y)).map(|p| p.id)
    }

    fn next_id(&self) -> u32 {
        self.parts.iter().map(|p| p.id).max().unwrap_or(0) + 1
    }

    pub fn count(&self, cat: Category) -> usize {
        self.parts.iter().filter(|p| p.kind.category() == cat).count()
    }

    /// Room for one more of this kind on the chassis?
    pub fn room_for(&self, kind: Kind) -> Result<(), String> {
        match kind.category() {
            Category::Sensor if self.count(Category::Sensor) >= parts::SENSOR_SLOTS => {
                Err(format!("The Mule has {} sensor slots, all taken", parts::SENSOR_SLOTS))
            }
            Category::Logic if self.count(Category::Logic) >= parts::LOGIC_SLOTS => {
                Err(format!("The Mule's logic board holds {} parts, all taken", parts::LOGIC_SLOTS))
            }
            Category::Drive if self.parts.iter().any(|p| p.kind == kind) => Err(format!("The Mule has one {}, already fitted", kind.name().to_lowercase())),
            Category::Weapon if self.parts.iter().any(|p| p.kind == kind) => Err(format!("The Mule has one {} mount, already taken", kind.name().to_lowercase())),
            _ => Ok(()),
        }
    }

    /// Is there room on the bench for a box at x, y (ignoring part `skip`)?
    /// Boxes keep a column for wires on either side and a row between them.
    pub fn fits(&self, x: i32, y: i32, skip: Option<u32>) -> bool {
        if x < 1 || y < 0 || x + BOX_W + 1 > BENCH_W || y + BOX_H > BENCH_H {
            return false;
        }
        self.parts.iter().filter(|p| Some(p.id) != skip).all(|p| x + BOX_W + 2 <= p.x || p.x + BOX_W + 2 <= x || y + BOX_H < p.y || p.y + BOX_H < y)
    }

    /// The nearest free spot to x, y, searching outwards.
    pub fn free_spot(&self, x: i32, y: i32, skip: Option<u32>) -> Option<(i32, i32)> {
        for r in 0..BENCH_W {
            for dy in -r..=r {
                for dx in [-r, r] {
                    if self.fits(x + dx, y + dy, skip) {
                        return Some((x + dx, y + dy));
                    }
                }
                if dy == -r || dy == r {
                    for dx in -r..=r {
                        if self.fits(x + dx, y + dy, skip) {
                            return Some((x + dx, y + dy));
                        }
                    }
                }
            }
        }
        None
    }

    pub fn add(&mut self, kind: Kind, x: i32, y: i32) -> Result<u32, String> {
        self.room_for(kind)?;
        let (x, y) = self.free_spot(x, y, None).ok_or("The bench is full")?;
        let id = self.next_id();
        self.parts.push(Part::new(id, kind, x, y));
        Ok(id)
    }

    pub fn remove(&mut self, id: u32) {
        self.parts.retain(|p| p.id != id);
        self.wires.retain(|w| w.from != id && w.to != id);
        if let Some(h) = &mut self.hull {
            h.pieces.retain(|p| p.part != Some(id));
        }
    }

    /// Keeps a built hull in step with the parts: a body whose part's mount
    /// changed on the bench moves to its new side (or comes off, when that
    /// side is full); a bumper's bar and ring swap when it changes to and
    /// from all round.
    pub fn refit(&mut self) {
        let Some(mut h) = self.hull.take() else { return };
        for part in self.parts.iter().filter(|p| !p.kind.mounts().is_empty()) {
            let Some(i) = h.pieces.iter().position(|q| q.part == Some(part.id)) else { continue };
            let want_key = crate::hull::piece_for(part.kind, part.mount);
            let side = crate::hull::side_of(&h.pieces[i]);
            let ok_side = part.mount == Mount::All || side == part.mount;
            if Some(h.pieces[i].key) == want_key && ok_side && h.pieces[i].face == crate::hull::Face::of(part.mount) {
                continue;
            }
            h.pieces.remove(i);
            if let Some(p) = h.suggest(part.kind, part.mount, Some(part.id)) {
                h.pieces.push(p);
            }
        }
        self.hull = Some(h);
    }

    /// The parts that need a body and have none on a built hull.
    pub fn unplaced(&self) -> Vec<u32> {
        self.hull.as_ref().map(|h| h.unplaced(self)).unwrap_or_default()
    }

    pub fn wire_into(&self, to: u32, port: usize) -> Option<usize> {
        self.wires.iter().position(|w| w.to == to && w.port == port)
    }

    /// Wires from's output into to's input `port`, replacing what was there.
    pub fn connect(&mut self, from: u32, to: u32, port: usize) -> Result<(), String> {
        let (Some(f), Some(t)) = (self.part(from), self.part(to)) else { return Err("No such part".into()) };
        if !f.kind.has_output() {
            return Err(format!("The {} has no output", f.kind.name().to_lowercase()));
        }
        if port >= t.kind.inputs().len() {
            return Err(format!("The {} has no input there", t.kind.name().to_lowercase()));
        }
        if from == to {
            return Err("A part cannot feed itself".into());
        }
        if let Some(i) = self.wire_into(to, port) {
            self.wires.remove(i);
        }
        self.wires.push(Wire { from, to, port });
        Ok(())
    }

    /// The text file.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        s.push_str("# An Icewire rover. One part or wire per line; edit freely.\n");
        s.push_str("# part <id> <kind> at <x> <y> [mount <side>] [mode <mode>] [value <n>]\n");
        s.push_str("# wire <from id> to <to id> <input>\n");
        if self.hull.is_some() {
            s.push_str("# paint <colour> <x0> <y0> <x1> <y1>, mark <x> <y> <glyph> <colour>,\n# piece <name> at <x> <y> [face <side>] [mirror] [part <id>]\n");
            s.push_str(FORMAT_HULL);
        } else {
            s.push_str(FORMAT);
        }
        s.push('\n');
        s.push_str(&format!("name {}\n", self.name));
        for p in &self.parts {
            s.push_str(&format!("part {} {} at {} {}", p.id, p.kind.key(), p.x, p.y));
            if !p.kind.mounts().is_empty() {
                s.push_str(&format!(" mount {}", p.mount.name()));
            }
            if !p.kind.modes().is_empty() {
                s.push_str(&format!(" mode {}", p.kind.modes()[p.mode]));
            }
            if p.kind.value().is_some() {
                s.push_str(&format!(" value {}", p.value));
            }
            s.push('\n');
        }
        for w in &self.wires {
            let port = self.part(w.to).map(|p| p.kind.inputs()[w.port]).unwrap_or("in");
            s.push_str(&format!("wire {} to {} {}\n", w.from, w.to, port));
        }
        if let Some(h) = &self.hull {
            for line in h.to_lines() {
                s.push_str(&line);
                s.push('\n');
            }
        }
        s
    }

    pub fn from_text(text: &str) -> Result<Design, String> {
        let mut d = Design { name: "Unnamed".into(), parts: Vec::new(), wires: Vec::new(), lua: None, bot: None, hull: None };
        let mut seen_header = false;
        let mut wires = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            let err = |m: &str| format!("line {}: {m}", n + 1);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with("icewire rover") {
                if line != FORMAT && line != FORMAT_HULL {
                    return Err(err("made by a newer Icewire"));
                }
                seen_header = true;
                continue;
            }
            let w: Vec<&str> = line.split_whitespace().collect();
            match w[0] {
                "name" => d.name = clean_name(line[4..].trim()),
                "part" => {
                    if w.len() < 6 || w[3] != "at" {
                        return Err(err("part <id> <kind> at <x> <y>"));
                    }
                    let id: u32 = w[1].parse().map_err(|_| err("bad part id"))?;
                    let kind = Kind::parse(w[2]).ok_or_else(|| err(&format!("no part called {}", w[2])))?;
                    let x: i32 = w[4].parse().map_err(|_| err("bad x"))?;
                    let y: i32 = w[5].parse().map_err(|_| err("bad y"))?;
                    if d.part(id).is_some() {
                        return Err(err("two parts with one id"));
                    }
                    let mut p = Part::new(id, kind, x.clamp(1, BENCH_W - BOX_W - 1), y.clamp(0, BENCH_H - BOX_H));
                    let mut i = 6;
                    while i + 1 < w.len() {
                        match w[i] {
                            "mount" => p.mount = Mount::parse(w[i + 1]).filter(|m| kind.mounts().contains(m)).ok_or_else(|| err("bad mount"))?,
                            "mode" => p.mode = kind.modes().iter().position(|m| *m == w[i + 1]).ok_or_else(|| err("bad mode"))?,
                            "value" => {
                                let v: f64 = w[i + 1].parse().map_err(|_| err("bad value"))?;
                                if let Some(spec) = kind.value() {
                                    p.value = if v.is_finite() { v.clamp(spec.min, spec.max) } else { spec.default };
                                }
                            }
                            other => return Err(err(&format!("unknown setting {other}"))),
                        }
                        i += 2;
                    }
                    d.parts.push(p);
                }
                "wire" => {
                    if w.len() != 5 || w[2] != "to" {
                        return Err(err("wire <from> to <to> <input>"));
                    }
                    let from: u32 = w[1].parse().map_err(|_| err("bad wire source"))?;
                    let to: u32 = w[3].parse().map_err(|_| err("bad wire target"))?;
                    wires.push((n + 1, from, to, w[4].to_string()));
                }
                "piece" | "paint" | "mark" => {
                    d.hull.get_or_insert_with(Hull::default).read_line(&w).map_err(|e| err(&e))?;
                }
                other => return Err(err(&format!("unknown line {other}"))),
            }
        }
        if !seen_header {
            return Err(format!("not a rover file (no \"{FORMAT}\" line)"));
        }
        for (line, from, to, port) in wires {
            let p = d.part(to).ok_or(format!("line {line}: no part {to}"))?;
            let port = p.kind.inputs().iter().position(|i| *i == port).ok_or(format!("line {line}: the {} has no input {port}", p.kind.name()))?;
            d.connect(from, to, port).map_err(|e| format!("line {line}: {e}"))?;
        }
        if let Some(h) = &d.hull {
            for p in &h.pieces {
                let Some(id) = p.part else { continue };
                let part = d.part(id).ok_or(format!("a {} piece is the body of part {id}, which is not there", p.key))?;
                if !p.piece().body_of.contains(&part.kind) {
                    return Err(format!("a {} piece cannot be the body of a {}", p.key, part.kind.name().to_lowercase()));
                }
                if h.pieces.iter().filter(|q| q.part == Some(id)).count() > 1 {
                    return Err(format!("part {id} has two pieces"));
                }
            }
        }
        Ok(d)
    }
}

/// Rover names: printable, short, no path characters.
pub fn clean_name(s: &str) -> String {
    let s: String = s.chars().filter(|c| c.is_alphanumeric() || " -_'.".contains(*c)).take(20).collect();
    let s = s.trim().trim_start_matches('.').to_string();
    if s.is_empty() { "Unnamed".into() } else { s }
}

/// The rover new players find in their garage: it heads for the beacon
/// at a steady pace and nothing more.
pub const STARTER: &str = "icewire rover 1
name Homer
part 1 compass at 4 3 mode bearing
part 2 number at 4 10 value 1
part 3 track-left at 34 2 value 60
part 4 track-right at 34 8 value 60
part 5 gyro at 34 14 value 2
wire 2 to 3 fwd
wire 2 to 4 fwd
wire 1 to 5 right
";

/// Sami's rover for the Puck: turns to face the other rover and shoves.
pub const TUMBLER: &str = "icewire rover 1
name Tumbler
part 1 compass at 4 2 mode bearing
part 2 number at 4 9 value 1
part 3 track-left at 40 2 value 85
part 4 track-right at 40 9 value 85
part 5 gyro at 40 16 value 3
wire 1 to 5 right
wire 2 to 3 fwd
wire 2 to 4 fwd
";

/// Ruben's rover for the boiler room: wanders in wide circles, shies
/// from walls and fires whenever another rover crosses its nose.
pub const SPROCKET: &str = "icewire rover 1
name Sprocket
part 1 radar at 4 2 mode bearing
part 2 compare at 22 2 mode > value -12
part 3 compare at 22 9 mode < value 12
part 4 and at 40 5
part 5 pellet-gun at 58 2
part 6 number at 4 16 value 1
part 7 track-left at 58 9 value 70
part 8 track-right at 58 16 value 50
part 9 whisker at 4 23 mount nose value 1
part 10 gyro at 58 23 value 100
wire 1 to 2 a
wire 1 to 3 a
wire 2 to 4 a
wire 3 to 4 b
wire 4 to 5 fire
wire 6 to 7 fwd
wire 6 to 8 fwd
wire 9 to 10 left
";

/// Ines's rover for laundry night: turns to face, keeps three or four
/// meters away, fires whenever it is aimed and lobs when it is far.
pub const KETTLE: &str = "icewire rover 1
name Kettle
part 1 radar at 4 2 mode bearing
part 2 radar at 4 9 mode distance
part 3 compare at 22 9 mode > value 4
part 4 compare at 22 16 mode < value 3
part 5 compare at 22 2 mode > value -10
part 6 compare at 40 2 mode < value 10
part 7 and at 40 9
part 8 track-left at 58 2 value 60
part 9 track-right at 58 9 value 60
part 10 gyro at 58 16 value 3
part 11 pellet-gun at 58 23
part 12 and at 40 16
part 13 lobber at 58 30
wire 3 to 12 a
wire 7 to 12 b
wire 12 to 13 fire
wire 2 to 13 range
wire 1 to 10 right
wire 1 to 5 a
wire 1 to 6 a
wire 5 to 7 a
wire 6 to 7 b
wire 7 to 11 fire
wire 2 to 3 a
wire 2 to 4 a
wire 3 to 8 fwd
wire 3 to 9 fwd
wire 4 to 8 back
wire 4 to 9 back
";

/// The dome's mystery rover: fires whenever it is aimed, lobs from range,
/// presses in while its charge is high and backs away when it is low.
pub const NIGHTJAR: &str = "icewire rover 1
name Nightjar
part 1 radar at 4 2 mode bearing
part 2 radar at 4 9 mode distance
part 3 compare at 22 2 mode > value -8
part 4 compare at 40 2 mode < value 8
part 5 and at 58 2
part 6 compare at 22 9 mode > value 3
part 7 and at 40 9
part 10 gauge at 4 16
part 11 compare at 22 23 mode > value 40
part 12 compare at 22 30 mode > value 2.5
part 13 and at 40 23
part 14 not at 40 30
part 15 track-left at 76 2 value 70
part 16 track-right at 76 9 value 60
part 17 gyro at 76 16 value 4
part 18 pellet-gun at 76 23
part 19 lobber at 76 30
wire 1 to 17 right
wire 1 to 3 a
wire 1 to 4 a
wire 3 to 5 a
wire 4 to 5 b
wire 2 to 6 a
wire 6 to 7 a
wire 5 to 7 b
wire 7 to 19 fire
wire 2 to 19 range
wire 5 to 18 fire
wire 10 to 11 a
wire 2 to 12 a
wire 11 to 13 a
wire 12 to 13 b
wire 13 to 15 fwd
wire 13 to 16 fwd
wire 11 to 14 in
wire 14 to 15 back
wire 14 to 16 back
";

/// Oskar's rover for the frozen lake: flat out for the beacon, always,
/// and wide on every corner.
pub const BLIXT: &str = "icewire rover 2
name Blixt
part 1 compass at 4 2 mode bearing
part 2 number at 4 9 value 1
part 3 track-left at 40 2 value 80
part 4 track-right at 40 9 value 80
part 5 gyro at 40 16 value 3
wire 1 to 5 right
wire 2 to 3 fwd
wire 2 to 4 fwd
paint amber 8 6 17 20
paint white 18 6 20 20
paint amber 21 6 30 20
piece hull at 8 6
piece wheels at 3 5 part 3
piece wheels at 31 5 mirror part 4
piece compass at 25 15 part 1
piece gyro at 25 11 part 5
piece headlight at 13 6
piece headlight at 23 6
piece taillight at 13 19
piece taillight at 23 19
";

/// Sami's second rover, Tumbler's big sibling: a Hauler, flat out.
pub const WALRUS: &str = "icewire rover 2
name Walrus
part 1 compass at 4 2 mode bearing
part 2 number at 4 9 value 1
part 3 track-left at 40 2 value 100
part 4 track-right at 40 9 value 100
part 5 gyro at 40 16 value 3
wire 1 to 5 right
wire 2 to 3 fwd
wire 2 to 4 fwd
paint slate 5 4 33 22
mark 17 5 ┃ white
mark 21 5 ┃ white
mark 17 6 ┃ white
mark 21 6 ┃ white
piece hull-hauler at 5 4
piece tread at 0 5 part 3
piece tread at 34 5 mirror part 4
piece compass at 25 15 part 1
piece gyro at 25 11 part 5
piece headlight at 10 4
piece headlight at 26 4
piece taillight at 10 21
piece taillight at 26 21
";

/// Ruben's rover for the dish farm: faces you, fires when it is aimed and
/// lobs from range, comes in fast from far and slowly from near.
pub const ECHO: &str = "icewire rover 2
name Echo
part 1 radar at 4 2 mode bearing
part 2 radar at 4 9 mode distance
part 3 compare at 22 2 mode > value -10
part 4 compare at 22 9 mode < value 10
part 5 and at 40 2
part 6 compare at 22 16 mode > value 4
part 7 number at 4 23 value 0.4
part 8 or at 40 16
part 9 compare at 22 23 mode > value 2
part 10 and at 58 23
part 11 track-left at 76 2 value 90
part 12 track-right at 76 9 value 90
part 13 gyro at 76 16 value 4
part 14 pellet-gun at 76 23
part 15 lobber at 76 30 value 4
wire 1 to 13 right
wire 1 to 3 a
wire 1 to 4 a
wire 3 to 5 a
wire 4 to 5 b
wire 5 to 14 fire
wire 2 to 6 a
wire 6 to 8 a
wire 7 to 8 b
wire 8 to 11 fwd
wire 8 to 12 fwd
wire 2 to 9 a
wire 9 to 10 a
wire 5 to 10 b
wire 10 to 15 fire
wire 2 to 15 range
paint white 8 6 30 9
paint blue 8 10 30 20
mark 11 7 ╲ white
mark 12 7 │ white
mark 13 7 ╱ white
mark 25 7 ╲ white
mark 26 7 │ white
mark 27 7 ╱ white
piece hull at 8 6
piece pods at 3 5 part 11
piece pods at 31 5 mirror part 12
piece gun at 15 0 part 14
piece lobber at 17 16 part 15
piece radar at 10 15 part 1
piece radar at 24 15 part 2
piece gyro at 25 11 part 13
piece headlight at 13 6
piece headlight at 23 6
piece taillight at 13 19
piece taillight at 23 19
";

/// Hana's own rover: hard for the beacon, easing off near a checkpoint
/// and wherever its sounder hears glaze ahead.
pub const MARMANDE: &str = "icewire rover 2
name Marmande
part 1 compass at 4 2 mode bearing
part 2 compass at 4 9 mode distance
part 3 compare at 22 9 mode < value 2.5
part 4 sounder at 4 16 mode glaze value 1
part 5 or at 40 9
part 6 not at 58 9
part 7 number at 4 23 value 0.6
part 8 or at 76 9
part 9 track-left at 94 2 value 95
part 10 track-right at 94 9 value 95
part 11 gyro at 94 16 value 6
wire 1 to 11 right
wire 2 to 3 a
wire 3 to 5 a
wire 4 to 5 b
wire 5 to 6 in
wire 6 to 8 a
wire 7 to 8 b
wire 8 to 9 fwd
wire 8 to 10 fwd
paint green 8 6 30 9
paint red 8 10 30 20
piece hull at 8 6
piece pods at 3 5 part 9
piece pods at 31 5 mirror part 10
piece compass at 25 15 part 1
piece compass at 11 15 part 2
piece gyro at 25 11 part 11
piece sounder at 15 16 part 4
piece headlight at 13 6
piece headlight at 23 6
piece taillight at 13 19
piece taillight at 23 19
";

/// The demo's fighter: heads for the other rover firing pellets, and lobs
/// slush at whatever distance the compass gives.
pub const SLEET: &str = "icewire rover 1
name Sleet
part 1 compass at 4 2 mode bearing
part 2 number at 4 9 value 1
part 3 compass at 4 16 mode distance
part 4 track-left at 34 2 value 70
part 5 track-right at 34 8 value 70
part 6 gyro at 34 14 value 3
part 7 pellet-gun at 34 20
part 8 lobber at 34 26
wire 2 to 4 fwd
wire 2 to 5 fwd
wire 1 to 6 right
wire 2 to 7 fire
wire 2 to 8 fire
wire 3 to 8 range
";

/// The demo's rover: steers for the beacon at full power and eases off
/// near it, so it makes the corners.
pub const COMET: &str = "icewire rover 1
name Comet
part 1 compass at 4 2 mode bearing
part 2 compass at 4 9 mode distance
part 3 compare at 22 9 mode > value 3
part 4 number at 4 16 value 0.4
part 5 or at 40 9
part 6 track-left at 58 2 value 100
part 7 track-right at 58 9 value 100
part 8 gyro at 58 16 value 8
wire 1 to 8 right
wire 2 to 3 a
wire 3 to 5 a
wire 4 to 5 b
wire 5 to 6 fwd
wire 5 to 7 fwd
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trips() {
        for src in [STARTER, TUMBLER, COMET, SPROCKET, KETTLE, NIGHTJAR, BLIXT, WALRUS, ECHO, MARMANDE] {
            let d = Design::from_text(src).unwrap();
            let again = Design::from_text(&d.to_text()).unwrap();
            assert_eq!(d, again);
        }
    }

    #[test]
    fn errors_name_the_line() {
        let e = Design::from_text("icewire rover 1\npart 1 laser at 3 3\n").unwrap_err();
        assert!(e.starts_with("line 2"), "{e}");
        assert!(Design::from_text("part 1 not at 3 3\n").is_err());
    }

    #[test]
    fn chassis_limits() {
        let mut d = Design::blank("t");
        assert!(d.add(Kind::Gyro, 0, 0).is_err());
        for _ in 0..parts::SENSOR_SLOTS {
            d.add(Kind::Bumper, 2, 2).unwrap();
        }
        assert!(d.add(Kind::Ranger, 2, 2).is_err());
    }

    #[test]
    fn one_wire_per_input() {
        let mut d = Design::from_text(STARTER).unwrap();
        d.connect(1, 3, 0).unwrap();
        assert_eq!(d.wires.iter().filter(|w| w.to == 3).count(), 1);
        assert!(d.connect(3, 4, 0).is_err());
        assert!(d.connect(1, 1, 0).is_err());
    }

    #[test]
    fn names_are_clean() {
        assert_eq!(clean_name("../../etc"), "etc");
        assert_eq!(clean_name("  "), "Unnamed");
        assert_eq!(clean_name("Ice Mule 2"), "Ice Mule 2");
    }
}

#[cfg(test)]
mod dress {
    use super::*;
    use crate::hull::{CHASSIS_KINDS, Colour};

    /// Prints the second season's rivals with their bodies on, for the
    /// constants above: cargo test --release dress_rivals -- --ignored --nocapture
    #[test]
    #[ignore]
    fn dress_rivals() {
        type Marks = &'static [(i32, i32, char)];
        let rivals: [(&str, &str, usize, usize, Colour, Colour, Marks); 4] = [
            (BLIXT, "wheels", 0, 1, Colour::Amber, Colour::White, &[]),
            (WALRUS, "tread", 2, 0, Colour::Slate, Colour::Slate, &[(17, 5, '┃'), (21, 5, '┃'), (17, 6, '┃'), (21, 6, '┃')]),
            (ECHO, "pods", 0, 3, Colour::Blue, Colour::White, &[(11, 7, '╲'), (12, 7, '│'), (13, 7, '╱'), (25, 7, '╲'), (26, 7, '│'), (27, 7, '╱')]),
            (MARMANDE, "pods", 0, 3, Colour::Red, Colour::Green, &[]),
        ];
        for (src, gear, chassis, scheme, a, b, marks) in rivals {
            let mut d = Design::from_text(src).unwrap();
            d.hull = None;
            let mut h = d.look();
            h.set_chassis(&CHASSIS_KINDS[chassis], &d);
            for p in h.pieces.iter_mut().filter(|p| p.key == "tread") {
                p.key = gear;
            }
            h.scheme(scheme, a, b);
            for &(x, y, ch) in marks {
                h.set_mark(x, y, Some((ch, Colour::White)));
            }
            d.hull = Some(h);
            println!("=== {}\n{}", d.name.to_uppercase(), d.to_text());
        }
    }
}
