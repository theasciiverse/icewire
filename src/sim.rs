//! The arena: a tile map, rovers as discs on ice, and fixed-step physics.
//! Every rover's wiring runs first, then all of them move together, so no
//! rover gains by going first. Same rovers, same result, every time.

use crate::brain::{Brain, Drive};
use crate::challenge::{self, Challenge, Goal};
use crate::design::Design;
use crate::bot::BotBrain;
use crate::chassis::Ground;
use crate::lua::LuaBrain;
use crate::geom::{deg, dir, heading_of, rad, wrap};
use crate::parts::{Kind, Mount, RANGER_MAX};
use std::collections::VecDeque;

pub const TICKS_PER_SEC: u32 = 60;
/// How long a bot has to answer each tick, unless a tournament says otherwise.
pub const BOT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(100);
pub const DT: f64 = 1.0 / TICKS_PER_SEC as f64;
/// Rover radius in meters; a tile is a meter.
pub const RADIUS: f64 = 0.35;
/// Acceleration from one track at full power, m/s^2.
pub const THRUST: f64 = 1.6;
/// Drag along and across the rover's heading (ice is slippery sideways).
pub const DRAG_FWD: f64 = 1.0;
pub const DRAG_SIDE: f64 = 3.0;
/// Speed kept per second while scraping along a wall.
const SCRAPE: f64 = 0.8;
/// Turn rates at full power, rad/s.
pub const TURN_TRACKS: f64 = 2.4;
pub const TURN_GYRO: f64 = 3.0;
const TURN_RESPONSE: f64 = 10.0;
const BOUNCE: f64 = 0.15;
const TRAIL: usize = 160;
/// Battle: every rover starts with this much charge.
pub const CHARGE: f64 = 100.0;
const PELLET_SPEED: f64 = 7.0;
const PELLET_RANGE: f64 = 8.0;
const PELLET_HIT: f64 = 5.0;
pub const PELLET_RELOAD: u32 = TICKS_PER_SEC / 2;
const PELLET_PUSH: f64 = 0.6;
/// A lob flies this fast over the ground, meters a second.
const LOB_SPEED: f64 = 5.0;
pub const LOB_SPLASH: f64 = 1.0;
const LOB_HIT: f64 = 15.0;
pub const LOB_RELOAD: u32 = TICKS_PER_SEC * 2;
const LOB_PUSH: f64 = 1.2;

pub struct Arena {
    pub w: i32,
    pub h: i32,
    solid: Vec<bool>,
    /// What each tile is underfoot.
    pub ground: Vec<Ground>,
    /// Checkpoint number (1-based) of each tile, 0 for none.
    pub cp: Vec<u8>,
    pub exit: Vec<bool>,
    /// Wall tiles that are windows (drawn with Jupiter behind them).
    pub window: Vec<bool>,
    /// Centre of each checkpoint, in order.
    pub cp_centres: Vec<(f64, f64)>,
    pub exit_centre: (f64, f64),
    pub starts: [(f64, f64); 2],
    pub ring: Option<(f64, f64, f64)>,
}

impl Arena {
    pub fn parse(ch: &Challenge) -> Arena {
        let rows: Vec<&str> = ch.map.lines().filter(|l| !l.is_empty()).collect();
        let h = rows.len() as i32;
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let n = (w * h) as usize;
        let mut a = Arena { w, h, solid: vec![false; n], ground: vec![Ground::Ice; n], cp: vec![0; n], exit: vec![false; n], window: vec![false; n], cp_centres: Vec::new(), exit_centre: (0.0, 0.0), starts: [(1.5, 1.5); 2], ring: None };
        let mut sums: Vec<(f64, f64, f64)> = Vec::new();
        let mut exit = (0.0, 0.0, 0.0);
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let i = y * w as usize + x;
                let centre = (x as f64 + 0.5, y as f64 + 0.5);
                match c {
                    '#' => a.solid[i] = true,
                    'W' => {
                        a.solid[i] = true;
                        a.window[i] = true;
                    }
                    ':' => a.ground[i] = Ground::Snow,
                    '=' => a.ground[i] = Ground::Glaze,
                    '^' => a.ground[i] = Ground::Rough,
                    // a checkpoint; 'a' to 'i' are 1 to 9 standing on glaze
                    '1'..='9' | 'a'..='i' => {
                        let k = if c.is_ascii_digit() { c as u8 - b'0' } else { c as u8 - b'a' + 1 };
                        if c.is_ascii_lowercase() {
                            a.ground[i] = Ground::Glaze;
                        }
                        a.cp[i] = k;
                        if sums.len() < k as usize {
                            sums.resize(k as usize, (0.0, 0.0, 0.0));
                        }
                        let s = &mut sums[k as usize - 1];
                        *s = (s.0 + centre.0, s.1 + centre.1, s.2 + 1.0);
                    }
                    'E' => {
                        a.exit[i] = true;
                        exit = (exit.0 + centre.0, exit.1 + centre.1, exit.2 + 1.0);
                    }
                    // a start stands on the same ground as the tile before it
                    'S' | 'T' => {
                        a.starts[(c == 'T') as usize] = centre;
                        if x > 0 {
                            a.ground[i] = a.ground[i - 1];
                        }
                    }
                    _ => {}
                }
            }
        }
        a.cp_centres = sums.iter().map(|s| (s.0 / s.2.max(1.0), s.1 / s.2.max(1.0))).collect();
        if exit.2 > 0.0 {
            a.exit_centre = (exit.0 / exit.2, exit.1 / exit.2);
        }
        a.ring = ch.ring.map(|r| (w as f64 / 2.0, h as f64 / 2.0, r));
        a
    }

    pub fn solid(&self, x: i32, y: i32) -> bool {
        x < 0 || y < 0 || x >= self.w || y >= self.h || self.solid[(y * self.w + x) as usize]
    }

    fn idx(&self, x: f64, y: f64) -> Option<usize> {
        let (tx, ty) = (x.floor() as i32, y.floor() as i32);
        (tx >= 0 && ty >= 0 && tx < self.w && ty < self.h).then(|| (ty * self.w + tx) as usize)
    }

    /// The ground at a point: plain ice off the map and under walls.
    pub fn ground_at(&self, x: f64, y: f64) -> Ground {
        self.idx(x, y).map(|i| self.ground[i]).unwrap_or_default()
    }

    pub fn cp_at(&self, x: f64, y: f64) -> u8 {
        self.idx(x, y).map(|i| self.cp[i]).unwrap_or(0)
    }

    pub fn exit_at(&self, x: f64, y: f64) -> bool {
        self.idx(x, y).map(|i| self.exit[i]).unwrap_or(false)
    }

    /// Distance along a ray to the first solid tile (grid traversal).
    fn ray_tiles(&self, x: f64, y: f64, dx: f64, dy: f64, max: f64) -> f64 {
        let (mut tx, mut ty) = (x.floor() as i32, y.floor() as i32);
        if self.solid(tx, ty) {
            return 0.0;
        }
        let big = f64::MAX;
        let (sx, sy) = (if dx > 0.0 { 1 } else { -1 }, if dy > 0.0 { 1 } else { -1 });
        let ddx = if dx != 0.0 { (1.0 / dx).abs() } else { big };
        let ddy = if dy != 0.0 { (1.0 / dy).abs() } else { big };
        let mut mx = if dx > 0.0 {
            ((tx + 1) as f64 - x) / dx
        } else if dx < 0.0 {
            (tx as f64 - x) / dx
        } else {
            big
        };
        let mut my = if dy > 0.0 {
            ((ty + 1) as f64 - y) / dy
        } else if dy < 0.0 {
            (ty as f64 - y) / dy
        } else {
            big
        };
        loop {
            let t;
            if mx < my {
                t = mx;
                mx += ddx;
                tx += sx;
            } else {
                t = my;
                my += ddy;
                ty += sy;
            }
            if t >= max {
                return max;
            }
            if self.solid(tx, ty) {
                return t;
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rover {
    pub x: f64,
    pub y: f64,
    /// Heading in radians, 0 up the map, clockwise.
    pub h: f64,
    pub vx: f64,
    pub vy: f64,
    pub spin: f64,
    pub drive: Drive,
    /// Touching something at nose, right, tail, left.
    pub bumps: [bool; 4],
    /// Fell off the ring, at this tick.
    pub fell: Option<u32>,
    /// Checkpoints passed.
    pub next_cp: usize,
    pub trail: VecDeque<(f64, f64)>,
    /// Battle charge, and when it ran out.
    pub charge: f64,
    pub stalled: Option<u32>,
    /// Ticks until each weapon is loaded again.
    pub reload_pellet: u32,
    pub reload_lob: u32,
    /// When it was last hit, for the flash.
    pub hit_at: Option<u32>,
    /// How far each track has rolled, left and right, meters (for the
    /// drawing; nothing drives by it).
    pub odo: [f64; 2],
    /// Where hits have scorched it, in its own meters (x right, y
    /// forward), the latest last (for the drawing).
    pub scorch: Vec<(f64, f64)>,
}

impl Rover {
    /// Marks a hit from this world point: a scorch on the hull's side
    /// facing it, kept in the rover's own frame so it turns with it.
    fn scorch_from(&mut self, wx: f64, wy: f64) {
        let (dx, dy) = (wx - self.x, wy - self.y);
        let (s, c) = (crate::geom::sin(self.h), crate::geom::cos(self.h));
        let (lx, ly) = (dx * c + dy * s, dx * s - dy * c);
        let d = lx.hypot(ly).max(1e-9);
        // just inside the plate's edge, towards where the hit came from
        let k = (d.min(0.24)) / d;
        self.scorch.push((lx * k, ly * k * 1.2));
        if self.scorch.len() > 24 {
            self.scorch.remove(0);
        }
    }

    /// Which side faces a world point: 0 nose, 1 right, 2 tail, 3 left;
    /// None right on top of it.
    fn side_of(&self, wx: f64, wy: f64) -> Option<usize> {
        let (dx, dy) = (wx - self.x, wy - self.y);
        let (s, c) = (crate::geom::sin(self.h), crate::geom::cos(self.h));
        let (lx, ly) = (dx * c + dy * s, dx * s - dy * c);
        if lx.hypot(ly) < 1e-6 {
            return None;
        }
        Some(if ly.abs() >= lx.abs() { if ly > 0.0 { 0 } else { 2 } } else if lx > 0.0 { 1 } else { 3 })
    }

    pub(crate) fn new(x: f64, y: f64, heading_deg: f64) -> Rover {
        Rover { x, y, h: rad(heading_deg), vx: 0.0, vy: 0.0, spin: 0.0, drive: Drive::default(), bumps: [false; 4], fell: None, next_cp: 0, trail: VecDeque::new(), charge: CHARGE, stalled: None, reload_pellet: 0, reload_lob: 0, hit_at: None, odo: [0.0, 0.0], scorch: Vec::new() }
    }

    /// Still in play: not off the ring, not out of charge.
    pub fn active(&self) -> bool {
        self.fell.is_none() && self.stalled.is_none()
    }

    pub fn speed(&self) -> f64 {
        (self.vx * self.vx + self.vy * self.vy).sqrt()
    }

    /// Heading in degrees, 0 to 360.
    pub fn heading_deg(&self) -> f64 {
        let d = deg(wrap(self.h));
        if d < 0.0 { d + 360.0 } else { d }
    }

    fn bump_toward(&mut self, nx: f64, ny: f64) {
        // nx, ny points from the rover to what it touched
        let rel = deg(wrap(heading_of(nx, ny) - self.h));
        let q = if rel.abs() <= 45.0 {
            0
        } else if rel > 45.0 && rel < 135.0 {
            1
        } else if rel < -45.0 && rel > -135.0 {
            3
        } else {
            2
        };
        self.bumps[q] = true;
    }
}

pub struct Entry {
    pub design: Design,
    /// Its body, as drawn in the arena.
    pub sketch: crate::hull::Sketch,
    /// How its body drives.
    pub build: crate::chassis::Build,
    /// For a Lua rover with a hull of its own: the parts its hull carries
    /// a body for, which are all its script may use. None: no limit.
    pub fitted: Option<Vec<Kind>>,
    pub brain: Brain,
    pub rover: Rover,
    /// A Lua rover's running script.
    pub lua: Option<LuaBrain>,
    /// A bot rover's running program.
    pub bot: Option<BotBrain>,
    /// Whether the bot's end has been put in the feed.
    bot_out_told: bool,
    /// The last script error put in the feed, so it is not repeated.
    last_error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Running,
    /// Finished, at this tick.
    Won(u32),
    Lost(&'static str),
    Draw,
}

/// A frozen pellet in flight.
#[derive(Clone, Debug)]
pub struct Pellet {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub owner: usize,
    pub flown: f64,
}

/// A ball of slush on its way down.
#[derive(Clone, Debug)]
pub struct Lob {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub t: u32,
    pub flight: u32,
}

/// A sensor beam drawn in the arena: from, to, and whether it hit.
#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

pub struct Sim {
    pub ch: &'static Challenge,
    pub arena: Arena,
    pub rovers: Vec<Entry>,
    pub tick: u32,
    pub outcome: Outcome,
    /// Things worth a line in the feed, with the tick they happened.
    pub events: Vec<(u32, String)>,
    /// The player's sensor beams this tick.
    pub beams: Vec<Beam>,
    pub pellets: Vec<Pellet>,
    pub lobs: Vec<Lob>,
    /// Where lobs landed and pellets broke, and when, for the effects.
    pub splashes: Vec<(f64, f64, u32, bool)>,
}

impl Sim {
    pub fn new(ch_index: usize, player: Design) -> Sim {
        let ch = &challenge::ALL[ch_index];
        let mut entrants = vec![player];
        if let Some(src) = ch.opponent {
            entrants.push(Design::from_text(src).expect("built-in rover"));
        }
        Sim::with(ch_index, entrants, BOT_TIMEOUT)
    }

    /// A run with these rovers at the challenge's starting spots (the
    /// first is the player's), bots allowed `timeout` a tick.
    pub fn with(ch_index: usize, entrants: Vec<Design>, timeout: std::time::Duration) -> Sim {
        Sim::on(&challenge::ALL[ch_index], entrants, timeout)
    }

    fn on(ch: &'static Challenge, entrants: Vec<Design>, timeout: std::time::Duration) -> Sim {
        let arena = Arena::parse(ch);
        let mut rovers = Vec::new();
        let mut events = vec![(0, format!("{}: go!", ch.name))];
        let mut add = |d: Design, i: usize| {
            let (x, y) = arena.starts[i];
            let lua = match d.lua.as_deref().map(LuaBrain::new) {
                Some(Ok(l)) => Some(l),
                Some(Err(e)) => {
                    events.push((0, format!("{}'s script will not load: {e}", d.name)));
                    None
                }
                None => None,
            };
            let bot = match &d.bot {
                Some(spec) => match BotBrain::start(spec, &d.name, ch.id, timeout) {
                    Ok(b) => Some(b),
                    Err(e) => {
                        events.push((0, format!("{}'s bot will not start: {e}", d.name)));
                        None
                    }
                },
                None => None,
            };
            let look = d.look();
            let fitted = match (&d.lua, &d.hull) {
                (Some(_), Some(h)) => Some(h.pieces.iter().flat_map(|p| p.piece().body_of.iter().copied()).collect()),
                _ => None,
            };
            rovers.push(Entry { brain: Brain::new(&d), sketch: crate::hull::Sketch::of(&look), build: crate::chassis::Build::of(&look, &d), fitted, design: d, rover: Rover::new(x, y, ch.headings[i.min(1)]), lua, bot, bot_out_told: false, last_error: None });
        };
        for (i, d) in entrants.into_iter().enumerate().take(2) {
            add(d, i);
        }
        Sim { ch, arena, rovers, tick: 0, outcome: Outcome::Running, events, beams: Vec::new(), pellets: Vec::new(), lobs: Vec::new(), splashes: Vec::new() }
    }

    pub fn secs(&self) -> f64 {
        self.tick as f64 / TICKS_PER_SEC as f64
    }

    /// Where rover `i`'s compass beacon is.
    pub fn beacon(&self, i: usize) -> (f64, f64) {
        match self.ch.goal {
            Goal::Race => {
                let r = &self.rovers[i].rover;
                let n = r.next_cp.min(self.arena.cp_centres.len().saturating_sub(1));
                self.arena.cp_centres.get(n).copied().unwrap_or((0.0, 0.0))
            }
            Goal::Maze => self.arena.exit_centre,
            Goal::Sumo | Goal::Battle => {
                let o = &self.rovers[(i + 1) % self.rovers.len()].rover;
                (o.x, o.y)
            }
        }
    }

    /// Distance from rover `i`'s hull along heading `a` to the first wall,
    /// rover or ring edge, at most `max`.
    fn cast(&self, i: usize, a: f64, max: f64) -> f64 {
        let r = &self.rovers[i].rover;
        let own = self.rovers[i].build.radius;
        let (dx, dy) = dir(a);
        let reach = max + own;
        let mut t = self.arena.ray_tiles(r.x, r.y, dx, dy, reach);
        for (j, oe) in self.rovers.iter().enumerate() {
            let o = &oe.rover;
            if j == i || o.fell.is_some() {
                continue;
            }
            // ray against a disc
            let (fx, fy) = (r.x - o.x, r.y - o.y);
            let b = fx * dx + fy * dy;
            let c = fx * fx + fy * fy - oe.build.radius * oe.build.radius;
            let disc = b * b - c;
            if disc >= 0.0 {
                let hit = -b - disc.sqrt();
                if hit >= 0.0 && hit < t {
                    t = hit;
                }
            }
        }
        if let Some((cx, cy, rr)) = self.arena.ring {
            let (fx, fy) = (r.x - cx, r.y - cy);
            let b = fx * dx + fy * dy;
            let c = fx * fx + fy * fy - rr * rr;
            let disc = b * b - c;
            if disc >= 0.0 {
                let hit = -b + disc.sqrt();
                if hit >= 0.0 && hit < t {
                    t = hit;
                }
            }
        }
        (t - own).clamp(0.0, max)
    }

    fn beam(&mut self, i: usize, a: f64, len: f64) {
        if i != 0 {
            return;
        }
        let r = &self.rovers[0].rover;
        let rad = self.rovers[0].build.radius;
        let (dx, dy) = dir(a);
        self.beams.push(Beam { x0: r.x + dx * rad, y0: r.y + dy * rad, x1: r.x + dx * (rad + len), y1: r.y + dy * (rad + len) });
    }

    /// Reads sensor part `p` of rover `i`.
    fn sense(&mut self, i: usize, p: usize) -> f64 {
        let part = &self.rovers[i].design.parts[p];
        let (kind, mount, mode, value) = (part.kind, part.mount, part.mode, part.value);
        self.read(i, kind, mount, mode, value)
    }

    /// Reads a sensor (or a weapon's loaded state) for rover `i`, with a
    /// part's settings. The wiring and Lua both come through here.
    pub fn read(&mut self, i: usize, kind: Kind, mount: Mount, mode: usize, value: f64) -> f64 {
        let r = &self.rovers[i].rover;
        let (rh, bumps, heading) = (r.h, r.bumps, r.heading_deg());
        let (rx, ry) = (r.x, r.y);
        let facing = rh + rad(mount.angle());
        match kind {
            Kind::Bumper => {
                let on = match mount {
                    Mount::All => bumps.iter().any(|b| *b),
                    m => bumps[Mount::SIDES.iter().position(|s| *s == m).unwrap_or(0)],
                };
                if on { 1.0 } else { 0.0 }
            }
            Kind::Whisker => {
                let mut hit = false;
                for off in [-30.0, 0.0, 30.0] {
                    let d = self.cast(i, facing + rad(off), value);
                    self.beam(i, facing + rad(off), d);
                    hit |= d < value;
                }
                if hit { 1.0 } else { 0.0 }
            }
            Kind::Ranger => {
                let d = self.cast(i, facing, RANGER_MAX);
                self.beam(i, facing, d);
                d
            }
            Kind::Compass => {
                let (bx, by) = self.beacon(i);
                let (dx, dy) = (bx - rx, by - ry);
                match mode {
                    0 => heading,
                    1 => deg(wrap(heading_of(dx, dy) - rh)),
                    _ => (dx * dx + dy * dy).sqrt(),
                }
            }
            Kind::Radar => match self.nearest(i) {
                Some((dx, dy)) => {
                    if mode == 0 {
                        deg(wrap(heading_of(dx, dy) - rh))
                    } else {
                        (dx * dx + dy * dy).sqrt()
                    }
                }
                None => {
                    if mode == 0 {
                        0.0
                    } else {
                        99.0
                    }
                }
            },
            Kind::Gauge => self.rovers[i].rover.charge,
            Kind::Sounder => {
                let g = self.ground_ahead(i, value);
                let hit = match mode {
                    0 => g != Ground::Ice,
                    1 => g == Ground::Snow,
                    2 => g == Ground::Glaze,
                    _ => g == Ground::Rough,
                };
                if hit { 1.0 } else { 0.0 }
            }
            Kind::PelletGun => {
                if self.rovers[i].rover.reload_pellet == 0 { 1.0 } else { 0.0 }
            }
            Kind::Lobber => {
                if self.rovers[i].rover.reload_lob == 0 { 1.0 } else { 0.0 }
            }
            _ => 0.0,
        }
    }

    /// The ground `ahead` meters in front of rover `i`'s nose.
    pub fn ground_ahead(&self, i: usize, ahead: f64) -> Ground {
        let r = &self.rovers[i].rover;
        let (dx, dy) = dir(r.h);
        let d = self.rovers[i].build.radius + ahead;
        self.arena.ground_at(r.x + dx * d, r.y + dy * d)
    }

    /// The offset to the nearest other rover still in play.
    fn nearest(&self, i: usize) -> Option<(f64, f64)> {
        let me = &self.rovers[i].rover;
        let mut best: Option<(f64, f64, f64)> = None;
        for (j, e) in self.rovers.iter().enumerate() {
            if j == i || !e.rover.active() {
                continue;
            }
            let (dx, dy) = (e.rover.x - me.x, e.rover.y - me.y);
            let d2 = dx * dx + dy * dy;
            if best.is_none_or(|b| d2 < b.2) {
                best = Some((dx, dy, d2));
            }
        }
        best.map(|b| (b.0, b.1))
    }

    fn who(&self, i: usize) -> String {
        self.rovers[i].design.name.clone()
    }

    /// Takes charge off rover `j` for a hit from world point `from`, less
    /// on a side its armour covers, and stalls it at 0.
    fn hurt(&mut self, j: usize, amount: f64, what: &str, from: (f64, f64)) {
        let tick = self.tick;
        let armour = self.rovers[j].build.armour;
        let r = &mut self.rovers[j].rover;
        let amount = match r.side_of(from.0, from.1) {
            Some(side) => crate::chassis::armoured(amount, armour[side]),
            None => amount,
        };
        if !r.active() {
            return;
        }
        r.charge = (r.charge - amount).max(0.0);
        r.hit_at = Some(tick);
        let charge = r.charge;
        if charge <= 0.0 {
            r.stalled = Some(tick);
            r.drive = Drive::default();
            let who = self.who(j);
            let mut w = who.chars();
            let who = w.next().map(|c| c.to_uppercase().collect::<String>() + w.as_str()).unwrap_or_default();
            self.events.push((tick, format!("{what}: {who} is out of charge and stalls")));
        } else {
            let who = self.who(j);
            self.events.push((tick, format!("{what} hits {who}: charge {charge:.0}")));
        }
    }

    /// Weapons: fire what was asked for, then move what is in the air.
    fn weapons(&mut self) {
        for (i, e) in self.rovers.iter_mut().enumerate() {
            let (gun_x, lob_x, rad) = (e.build.gun_x, e.build.lob_x, e.build.radius);
            let r = &mut e.rover;
            r.reload_pellet = r.reload_pellet.saturating_sub(1);
            r.reload_lob = r.reload_lob.saturating_sub(1);
            if !r.active() {
                continue;
            }
            let (fx, fy) = dir(r.h);
            // the rover's right, for guns that sit off the middle
            let (rx, ry) = (-fy, fx);
            if r.drive.fire && r.reload_pellet == 0 {
                r.reload_pellet = PELLET_RELOAD;
                let nose = rad + 0.05;
                let (ox, oy) = if gun_x != 0.0 { (rx * gun_x, ry * gun_x) } else { (0.0, 0.0) };
                self.pellets.push(Pellet { x: r.x + fx * nose + ox, y: r.y + fy * nose + oy, vx: fx * PELLET_SPEED + r.vx, vy: fy * PELLET_SPEED + r.vy, owner: i, flown: 0.0 });
                if gun_x != 0.0 {
                    r.spin += crate::chassis::Build::recoil(gun_x);
                }
            }
            if let Some(range) = r.drive.lob
                && r.reload_lob == 0
            {
                r.reload_lob = LOB_RELOAD;
                let flight = ((range / LOB_SPEED) * TICKS_PER_SEC as f64).round().max(1.0) as u32;
                let (ox, oy) = if lob_x != 0.0 { (rx * lob_x, ry * lob_x) } else { (0.0, 0.0) };
                self.lobs.push(Lob { x0: r.x + ox, y0: r.y + oy, x1: r.x + fx * range + ox, y1: r.y + fy * range + oy, t: 0, flight });
            }
        }
        // pellets
        let mut k = 0;
        while k < self.pellets.len() {
            let p = &mut self.pellets[k];
            p.x += p.vx * DT;
            p.y += p.vy * DT;
            p.flown += (p.vx * p.vx + p.vy * p.vy).sqrt() * DT;
            let (px, py, owner) = (p.x, p.y, p.owner);
            let mut gone = p.flown > PELLET_RANGE;
            if self.arena.solid(px.floor() as i32, py.floor() as i32) {
                gone = true;
                self.splashes.push((px, py, self.tick, false));
            }
            if !gone {
                let hit = (0..self.rovers.len()).find(|&j| {
                    let r = &self.rovers[j].rover;
                    let rad = self.rovers[j].build.radius;
                    j != owner && r.fell.is_none() && (r.x - px).powi(2) + (r.y - py).powi(2) < rad * rad
                });
                if let Some(j) = hit {
                    gone = true;
                    let p = &self.pellets[k];
                    let s = (p.vx * p.vx + p.vy * p.vy).sqrt().max(1e-9);
                    let (ux, uy) = (p.vx / s, p.vy / s);
                    let light = self.rovers[j].build.light;
                    let r = &mut self.rovers[j].rover;
                    r.vx += ux * PELLET_PUSH * light;
                    r.vy += uy * PELLET_PUSH * light;
                    r.scorch_from(px, py);
                    self.splashes.push((px, py, self.tick, false));
                    if self.ch.goal == Goal::Battle {
                        self.hurt(j, PELLET_HIT, "A pellet", (px, py));
                    }
                }
            }
            if gone {
                self.pellets.remove(k);
            } else {
                k += 1;
            }
        }
        // lobs
        let mut k = 0;
        while k < self.lobs.len() {
            self.lobs[k].t += 1;
            if self.lobs[k].t < self.lobs[k].flight {
                k += 1;
                continue;
            }
            let l = self.lobs.remove(k);
            self.splashes.push((l.x1, l.y1, self.tick, true));
            for j in 0..self.rovers.len() {
                let light = self.rovers[j].build.light;
                let rad = self.rovers[j].build.radius;
                let r = &mut self.rovers[j].rover;
                if r.fell.is_some() {
                    continue;
                }
                let (dx, dy) = (r.x - l.x1, r.y - l.y1);
                let d = (dx * dx + dy * dy).sqrt();
                if d < LOB_SPLASH + rad {
                    let (ux, uy) = if d > 1e-9 { (dx / d, dy / d) } else { (0.0, 0.0) };
                    r.vx += ux * LOB_PUSH * light;
                    r.vy += uy * LOB_PUSH * light;
                    r.scorch_from(l.x1, l.y1);
                    if self.ch.goal == Goal::Battle {
                        self.hurt(j, LOB_HIT, "A slush ball", (l.x1, l.y1));
                    }
                }
            }
        }
        self.splashes.retain(|s| self.tick < s.2 + 30);
    }

    /// One fixed step of the whole arena.
    pub fn step(&mut self) {
        if self.outcome != Outcome::Running {
            return;
        }
        self.beams.clear();
        // 1. every rover thinks: bots hear this tick's readings first, the
        // rest think, then the bots' answers are taken, all before anyone
        // moves
        for i in 0..self.rovers.len() {
            if self.rovers[i].rover.active()
                && let Some(mut bot) = self.rovers[i].bot.take()
            {
                bot.send(self, i);
                self.rovers[i].bot = Some(bot);
            }
        }
        let mut deadline = None;
        for i in 0..self.rovers.len() {
            if !self.rovers[i].rover.active() {
                continue;
            }
            if let Some(mut bot) = self.rovers[i].bot.take() {
                let timeout = bot.timeout;
                let drive = bot.collect(*deadline.get_or_insert_with(|| std::time::Instant::now() + timeout));
                if let Some(why) = &bot.dead
                    && !self.rovers[i].bot_out_told
                {
                    let name = self.rovers[i].design.name.clone();
                    self.events.push((self.tick, format!("{name}'s bot is out: {why}")));
                    self.rovers[i].bot_out_told = true;
                }
                self.rovers[i].bot = Some(bot);
                self.rovers[i].rover.drive = drive;
                continue;
            }
            if self.rovers[i].design.bot.is_some() {
                self.rovers[i].rover.drive = Drive::default();
                continue;
            }
            if let Some(mut lua) = self.rovers[i].lua.take() {
                let drive = lua.tick(self, i);
                if lua.error != self.rovers[i].last_error {
                    if let Some(e) = &lua.error {
                        let name = self.rovers[i].design.name.clone();
                        self.events.push((self.tick, format!("{name}'s script: {e}")));
                    }
                    self.rovers[i].last_error = lua.error.clone();
                }
                self.rovers[i].lua = Some(lua);
                self.rovers[i].rover.drive = drive;
                continue;
            }
            if self.rovers[i].design.lua.is_some() {
                self.rovers[i].rover.drive = Drive::default();
                continue;
            }
            let mut brain = self.rovers[i].brain.clone();
            let design = self.rovers[i].design.clone();
            let drive = brain.step(&design, |p| self.sense(i, p));
            self.rovers[i].brain = brain;
            self.rovers[i].rover.drive = drive;
        }
        // 2. every rover moves
        let arena = &self.arena;
        for e in self.rovers.iter_mut() {
            let b = &e.build;
            let r = &mut e.rover;
            if r.fell.is_some() {
                continue;
            }
            let Drive { left, right, gyro, .. } = r.drive;
            // what it stands on; on plain ice every factor is one
            let ground = arena.ground_at(r.x, r.y);
            // the build: at the reference every factor is exactly one
            let mut want = b.steer(left, right, ground) * TURN_TRACKS + gyro * TURN_GYRO;
            if b.com_x != 0.0 {
                want += b.pull(left, right);
            }
            r.spin += (want - r.spin) * (TURN_RESPONSE * DT * b.nimble).min(1.0);
            r.h = wrap(r.h + r.spin * DT);
            let (fx, fy) = dir(r.h);
            let acc = b.thrust(left, right, ground) * THRUST;
            r.vx += fx * acc * DT;
            r.vy += fy * acc * DT;
            let along = r.vx * fx + r.vy * fy;
            let side = r.vx * -fy + r.vy * fx;
            let (drag_fwd, drag_side) = b.drag(ground);
            let along = along * (1.0 - DRAG_FWD * drag_fwd * DT);
            let side = side * (1.0 - DRAG_SIDE * drag_side * DT);
            r.vx = fx * along - fy * side;
            r.vy = fy * along + fx * side;
            r.x += r.vx * DT;
            r.y += r.vy * DT;
            // the tracks roll with the speed along, the inner one slower in
            // a turn
            let along = r.vx * fx + r.vy * fy;
            r.odo[0] += (along + r.spin * 0.3) * DT;
            r.odo[1] += (along - r.spin * 0.3) * DT;
            r.bumps = [false; 4];
        }
        // 3. rovers push each other
        for i in 0..self.rovers.len() {
            for j in i + 1..self.rovers.len() {
                if self.rovers[i].rover.fell.is_some() || self.rovers[j].rover.fell.is_some() {
                    continue;
                }
                let (a, b) = self.rovers.split_at_mut(j);
                // a shove splits by mass: the heavier gives less
                let (ma, mb) = (a[i].build.mass, b[0].build.mass);
                let (ra, rb) = (a[i].build.radius, b[0].build.radius);
                // touching distance; for equal discs exactly as it always was
                let (reach, reach2) = if ra == rb { (2.0 * ra, 4.0 * ra * ra) } else { (ra + rb, (ra + rb) * (ra + rb)) };
                let (wa, wb) = (2.0 * mb / (ma + mb), 2.0 * ma / (ma + mb));
                let (a, b) = (&mut a[i].rover, &mut b[0].rover);
                let (dx, dy) = (a.x - b.x, a.y - b.y);
                let d2 = dx * dx + dy * dy;
                if d2 < reach2 && d2 > 0.0 {
                    let d = d2.sqrt();
                    let (nx, ny) = (dx / d, dy / d);
                    let push = (reach - d) / 2.0;
                    a.x += nx * push * wa;
                    a.y += ny * push * wa;
                    b.x -= nx * push * wb;
                    b.y -= ny * push * wb;
                    let rel = (a.vx - b.vx) * nx + (a.vy - b.vy) * ny;
                    if rel < 0.0 {
                        let j = -(1.0 + BOUNCE) * rel / 2.0;
                        a.vx += nx * j * wa;
                        a.vy += ny * j * wa;
                        b.vx -= nx * j * wb;
                        b.vy -= ny * j * wb;
                    }
                    a.bump_toward(-nx, -ny);
                    b.bump_toward(nx, ny);
                }
            }
        }
        // 4. walls push rovers
        for e in self.rovers.iter_mut() {
            let rad = e.build.radius;
            let r = &mut e.rover;
            if r.fell.is_some() {
                continue;
            }
            for _ in 0..2 {
                for ty in (r.y - rad).floor() as i32..=(r.y + rad).floor() as i32 {
                    for tx in (r.x - rad).floor() as i32..=(r.x + rad).floor() as i32 {
                        if !self.arena.solid(tx, ty) {
                            continue;
                        }
                        let px = r.x.clamp(tx as f64, tx as f64 + 1.0);
                        let py = r.y.clamp(ty as f64, ty as f64 + 1.0);
                        let (dx, dy) = (r.x - px, r.y - py);
                        let d2 = dx * dx + dy * dy;
                        if d2 >= rad * rad {
                            continue;
                        }
                        let (nx, ny, d) = if d2 > 0.0 {
                            let d = d2.sqrt();
                            (dx / d, dy / d, d)
                        } else {
                            // centre inside a wall: push back the way it came
                            let s = r.speed().max(1e-9);
                            (-r.vx / s, -r.vy / s, 0.0)
                        };
                        r.x += nx * (rad - d);
                        r.y += ny * (rad - d);
                        let vn = r.vx * nx + r.vy * ny;
                        if vn < 0.0 {
                            r.vx -= (1.0 + BOUNCE) * vn * nx;
                            r.vy -= (1.0 + BOUNCE) * vn * ny;
                        }
                        // scraping along the wall costs speed
                        let k = 1.0 - SCRAPE * DT;
                        r.vx *= k;
                        r.vy *= k;
                        r.bump_toward(-nx, -ny);
                    }
                }
            }
        }
        // 5. weapons
        self.weapons();
        self.tick += 1;
        // 6. the rules
        for i in 0..self.rovers.len() {
            let tick = self.tick;
            let r = &mut self.rovers[i].rover;
            if r.fell.is_some() {
                continue;
            }
            if tick.is_multiple_of(4) {
                r.trail.push_back((r.x, r.y));
                if r.trail.len() > TRAIL {
                    r.trail.pop_front();
                }
            }
            if let Some((cx, cy, rr)) = self.arena.ring {
                let (dx, dy) = (r.x - cx, r.y - cy);
                if dx * dx + dy * dy > rr * rr {
                    r.fell = Some(tick);
                    let who = self.rovers[i].design.name.clone();
                    self.events.push((tick, format!("{who} slides off the ring")));
                }
            }
        }
        let secs = self.secs();
        match self.ch.goal {
            Goal::Race => {
                let n = self.arena.cp_centres.len();
                for i in 0..self.rovers.len() {
                    let r = &mut self.rovers[i].rover;
                    if r.next_cp >= n || self.arena.cp_at(r.x, r.y) as usize != r.next_cp + 1 {
                        continue;
                    }
                    r.next_cp += 1;
                    let k = r.next_cp;
                    // the other rover's checkpoints go in the feed by name
                    let msg = match (i, k == n) {
                        (0, true) => format!("Finish! {secs:.2} s"),
                        (0, false) => format!("Checkpoint {k} of {n} at {secs:.1} s"),
                        (_, true) => format!("{} is home at {secs:.2} s", self.who(i)),
                        (_, false) => format!("{} passes {k} of {n} at {secs:.1} s", self.who(i)),
                    };
                    self.events.push((self.tick, msg));
                }
                let home = |i: usize| self.rovers.get(i).is_some_and(|e| e.rover.next_cp == n);
                self.outcome = match (home(0), home(1)) {
                    (true, true) => Outcome::Draw,
                    (true, false) => Outcome::Won(self.tick),
                    (false, true) => Outcome::Lost("the other rover was home first"),
                    _ => Outcome::Running,
                };
            }
            Goal::Maze => {
                let r = &self.rovers[0].rover;
                if self.arena.exit_at(r.x, r.y) {
                    self.events.push((self.tick, format!("{} {secs:.2} s", if self.ch.outside { "There it is!" } else { "Through the hatch!" })));
                    self.outcome = Outcome::Won(self.tick);
                }
            }
            Goal::Sumo => {
                let me = self.rovers[0].rover.fell.is_some();
                let them = self.rovers.get(1).map(|e| e.rover.fell.is_some()).unwrap_or(false);
                if me {
                    self.outcome = Outcome::Lost("pushed out of the ring");
                } else if them {
                    let name = self.rovers[1].design.name.clone();
                    self.events.push((self.tick, format!("{name} is out! {secs:.2} s")));
                    self.outcome = Outcome::Won(self.tick);
                }
            }
            Goal::Battle => {
                let them = self.rovers.iter().skip(1).all(|e| e.rover.stalled.is_some());
                if self.rovers[0].rover.stalled.is_some() && them {
                    self.outcome = Outcome::Draw;
                } else if self.rovers[0].rover.stalled.is_some() {
                    self.outcome = Outcome::Lost("out of charge");
                } else if self.rovers.iter().skip(1).all(|e| e.rover.stalled.is_some()) {
                    self.outcome = Outcome::Won(self.tick);
                }
            }
        }
        if self.outcome == Outcome::Running && secs >= self.ch.limit {
            self.events.push((self.tick, "Time!".to_string()));
            self.outcome = match self.ch.goal {
                Goal::Sumo => Outcome::Draw,
                Goal::Battle => {
                    let mine = self.rovers[0].rover.charge;
                    let theirs = self.rovers.iter().skip(1).map(|e| e.rover.charge).fold(0.0, f64::max);
                    if mine > theirs {
                        Outcome::Won(self.tick)
                    } else if mine < theirs {
                        Outcome::Lost("time ran out with less charge left")
                    } else {
                        Outcome::Draw
                    }
                }
                _ => Outcome::Lost("out of time"),
            };
        }
    }

    /// Runs until the challenge ends or `max_ticks` pass.
    #[cfg(test)]
    pub fn run(&mut self, max_ticks: u32) {
        for _ in 0..max_ticks {
            if self.outcome != Outcome::Running {
                break;
            }
            self.step();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(ch: &str, src: &str) -> Sim {
        let d = Design::from_text(src).unwrap();
        let mut s = Sim::new(challenge::by_id(ch).unwrap(), d);
        s.run(u32::MAX);
        s
    }

    use crate::design::COMET as RACER;

    /// Follows the right-hand wall: turns left when the nose sees a wall,
    /// gently right when the right side opens up.
    const FOLLOWER: &str = "icewire rover 1
name Follower
part 1 ranger at 4 2 mount nose
part 2 compare at 20 2 mode < value 0.9
part 3 ranger at 4 9 mount right
part 4 compare at 20 9 mode > value 1.1
part 5 number at 4 16 value 1
part 6 not at 20 16
part 7 and at 36 9
part 8 track-left at 60 2 value 70
part 9 track-right at 60 8 value 70
part 10 gyro at 60 14 value 60
wire 1 to 2 a
wire 3 to 4 a
wire 2 to 6 in
wire 4 to 7 a
wire 6 to 7 b
wire 5 to 8 fwd
wire 5 to 9 fwd
wire 7 to 10 right
wire 2 to 10 left
";

    /// Heads for the other rover firing all the time.
    const GUNNER: &str = "icewire rover 1
name Gunner
part 1 compass at 4 2 mode bearing
part 2 number at 4 9 value 1
part 3 track-left at 34 2 value 50
part 4 track-right at 34 8 value 50
part 5 gyro at 34 14 value 3
part 6 pellet-gun at 34 20
wire 2 to 3 fwd
wire 2 to 4 fwd
wire 1 to 5 right
wire 2 to 6 fire
";

    /// The gunner with a lobber aimed by the compass distance.
    const BRAWLER: &str = "icewire rover 1
name Brawler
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

    /// A tunable fighter: approach power, turn, stand-off, back-off, aim.
    fn fighter(p: u32, g: u32, far: f64, near: f64, aim: f64) -> String {
        format!(
            "icewire rover 1
name Fighter
part 1 compass at 4 2 mode bearing
part 2 number at 4 9 value 1
part 3 compass at 4 16 mode distance
part 4 track-left at 76 2 value {p}
part 5 track-right at 76 9 value {p}
part 6 gyro at 76 16 value {g}
part 7 pellet-gun at 76 23
part 8 lobber at 76 30
part 9 compare at 22 16 mode > value {far}
part 10 compare at 22 23 mode < value {near}
part 11 compare at 22 2 mode > value -{aim}
part 12 compare at 40 2 mode < value {aim}
part 13 and at 58 2
wire 1 to 6 right
wire 1 to 11 a
wire 1 to 12 a
wire 11 to 13 a
wire 12 to 13 b
wire 13 to 7 fire
wire 2 to 8 fire
wire 3 to 8 range
wire 3 to 9 a
wire 3 to 10 a
wire 9 to 4 fwd
wire 9 to 5 fwd
wire 10 to 4 back
wire 10 to 5 back
"
        )
    }

    fn won(s: &Sim) -> bool {
        matches!(s.outcome, Outcome::Won(_))
    }

    /// How each kind of track does with the same wiring on a Mule: cargo
    /// test --release tracks_table -- --ignored --nocapture
    #[test]
    #[ignore]
    fn tracks_table() {
        let cases: Vec<(&str, String)> = vec![
            ("ring-hall", crate::design::STARTER.to_string()),
            ("ring-hall", RACER.to_string()),
            ("long-window", RACER.to_string()),
            ("cold-stores", FOLLOWER.to_string()),
            ("puck", crate::design::STARTER.replace("value 60", "value 100")),
            ("boiler-room", GUNNER.to_string()),
            ("dome", fighter(80, 5, 1.0, 0.0, 10.0)),
        ];
        for (ch, src) in cases {
            let mut row = format!("{ch:<12} {:<10}", Design::from_text(&src).unwrap().name);
            for t in ["tread", "wheels", "studs", "skis", "pods", "legs", "spider", "hover"] {
                let mut d = Design::from_text(&src).unwrap();
                let mut h = d.look();
                for p in h.pieces.iter_mut().filter(|p| p.key == "tread") {
                    p.key = t;
                }
                d.hull = Some(h);
                let mut s = Sim::new(challenge::by_id(ch).unwrap(), d);
                s.run(u32::MAX);
                let res = match s.outcome {
                    Outcome::Won(_) => format!("won {:.1}s {}*", s.secs(), s.ch.stars(s.secs(), s.rovers[0].rover.charge)),
                    _ => "lost".to_string(),
                };
                row.push_str(&format!("  {t}: {res:<13}"));
            }
            println!("{row}");
        }
    }

    /// Tries maps for a maze before one is picked: MAPS=<folder> cargo
    /// test --release maze_candidates -- --ignored --nocapture runs the
    /// follower on treads and other gear through every map in it.
    #[test]
    #[ignore]
    fn maze_candidates() {
        let Ok(dir) = std::env::var("MAPS") else { return };
        for f in std::fs::read_dir(dir).unwrap() {
            let f = f.unwrap().path();
            let map: &'static str = std::fs::read_to_string(&f).unwrap().leak();
            let base = &challenge::ALL[challenge::by_id("ridge").unwrap()];
            let ch: &'static Challenge = Box::leak(Box::new(Challenge { map, ..base.clone() }));
            let mut row = f.file_stem().unwrap().to_string_lossy().to_string();
            for t in ["tread", "wheels", "studs", "pods", "legs", "spider", "skis", "hover"] {
                let mut s = Sim::on(ch, vec![on_gear(FOLLOWER, t)], BOT_TIMEOUT);
                s.run(u32::MAX);
                row.push_str(&format!(" {t}:{}", if won(&s) { format!("{:.0}", s.secs()) } else { "-".into() }));
            }
            println!("map {row}");
        }
    }

    /// This rover with its treads swapped for another running gear.
    fn on_gear(src: &str, gear: &'static str) -> Design {
        let mut d = Design::from_text(src).unwrap();
        d.hull = None;
        let mut h = d.look();
        for p in h.pieces.iter_mut().filter(|p| p.key == "tread") {
            p.key = gear;
        }
        d.hull = Some(h);
        d
    }

    /// A rover for the finale: flat out, easing off near a checkpoint and
    /// (with a sounder) before the glaze, on this running gear.
    fn crosser(near: f64, ease: f64, gyro: u32, ahead: f64, gear: &'static str) -> Design {
        let src = crate::design::MARMANDE.lines().filter(|l| !["paint", "piece", "mark"].iter().any(|w| l.starts_with(w))).collect::<Vec<_>>().join("\n");
        let mut d = Design::from_text(&src.replace("icewire rover 2", "icewire rover 1")).unwrap();
        for p in &mut d.parts {
            match p.kind {
                Kind::TrackLeft | Kind::TrackRight => p.value = 100.0,
                Kind::Compare => p.value = near,
                Kind::Number => p.value = ease,
                Kind::Sounder => p.value = ahead,
                Kind::Gyro => p.value = gyro as f64,
                _ => {}
            }
        }
        on_gear(&d.to_text(), gear)
    }

    /// Homer with more power, on a chassis and running gear, with ballast.
    fn shover(power: u32, gyro: u32, chassis: usize, gear: &'static str, ballast: usize) -> Design {
        let src = crate::design::STARTER.replace("value 60", &format!("value {power}")).replace("gyro at 34 14 value 2", &format!("gyro at 34 14 value {gyro}"));
        let mut d = on_gear(&src, gear);
        let mut h = d.hull.take().unwrap();
        h.set_chassis(&crate::hull::CHASSIS_KINDS[chassis], &d);
        for _ in 0..ballast {
            'spot: for y in 9..crate::hull::PLATE_H {
                for x in 10..28 {
                    let p = crate::hull::Placed { key: "ballast", x, y, face: crate::hull::Face::N, mirror: false, part: None };
                    if h.fits(&p, None) {
                        h.pieces.push(p);
                        break 'spot;
                    }
                }
            }
        }
        d.hull = Some(h);
        d
    }

    /// What wins the plug and the finale, and by how much: cargo test
    /// --release search_outside -- --ignored --nocapture.
    #[test]
    #[ignore]
    fn search_outside() {
        let mut found: Vec<(&str, f64, String)> = Vec::new();
        let mut go = |ch: &'static str, d: Design, what: String| {
            let c = &challenge::ALL[challenge::by_id(ch).unwrap()];
            if crate::stock::hull_cost(&d.look()) > c.budget {
                return;
            }
            let mut s = Sim::new(challenge::by_id(ch).unwrap(), d);
            s.run(u32::MAX);
            if won(&s) {
                found.push((ch, s.secs(), what));
            }
        };
        let gears = ["tread", "wheels", "studs", "skis", "pods", "legs", "spider", "hover"];
        for gear in gears {
            for chassis in 0..3 {
                for ballast in 0..3 {
                    for power in [60, 80, 100] {
                        for gyro in [2, 4, 6] {
                            go("plug", shover(power, gyro, chassis, gear, ballast), format!("{gear} chassis {chassis} ballast {ballast} power {power} gyro {gyro}"));
                            go("long-way-home", shover(power, gyro, chassis, gear, ballast), format!("{gear} chassis {chassis} ballast {ballast} power {power} gyro {gyro}"));
                        }
                    }
                }
            }
            for near in [1.0, 2.0, 3.0, 4.0] {
                for ease in [0.3, 0.6, 0.8] {
                    for gyro in [4, 7, 10] {
                        for ahead in [0.0, 1.0, 2.0] {
                            go("long-way-home", crosser(near, ease, gyro, ahead, gear), format!("{gear} near {near} ease {ease} gyro {gyro} ahead {ahead}"));
                            go("mirror", crosser(near, ease, gyro, ahead, gear), format!("{gear} near {near} ease {ease} gyro {gyro} ahead {ahead}"));
                        }
                    }
                }
            }
        }
        found.sort_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap());
        for ch in ["plug", "long-way-home", "mirror"] {
            for gear in gears {
                let of: Vec<_> = found.iter().filter(|f| f.0 == ch && f.2.starts_with(gear)).collect();
                if let Some(f) = of.first() {
                    println!("best {ch:<14} {:>5.1}s of {:>3}  {}", f.1, of.len(), f.2);
                }
            }
        }
    }

    /// Every running gear in every challenge outside, with a few wirings:
    /// cargo test --release outside_table -- --ignored --nocapture. No
    /// gear should be best everywhere, and none useless everywhere.
    #[test]
    #[ignore]
    fn outside_table() {
        let homer = crate::design::STARTER;
        let brute = homer.replace("value 60", "value 100").replace("gyro at 34 14 value 2", "gyro at 34 14 value 4");
        let f = fighter(80, 5, 1.0, 0.0, 10.0);
        let mut cases: Vec<(&str, String)> = Vec::new();
        for ch in ["landing-field", "mirror", "long-way-home"] {
            for src in [homer, &brute, RACER, crate::design::MARMANDE] {
                cases.push((ch, src.to_string()));
            }
        }
        cases.push(("ridge", FOLLOWER.to_string()));
        cases.push(("plug", homer.to_string()));
        cases.push(("plug", brute.clone()));
        for src in [GUNNER, BRAWLER, &f] {
            cases.push(("dish-farm", src.to_string()));
        }
        for (ch, src) in cases {
            let mut row = format!("{ch:<14}{:<10}", Design::from_text(&src).unwrap().name);
            for t in ["tread", "wheels", "studs", "skis", "pods", "legs", "spider", "hover"] {
                let mut s = Sim::new(challenge::by_id(ch).unwrap(), on_gear(&src, t));
                s.run(u32::MAX);
                let charge = s.rovers[0].rover.charge;
                let res = match s.outcome {
                    Outcome::Won(_) if s.ch.goal == Goal::Battle => format!("{charge:.0}% {}*", s.ch.stars(s.secs(), charge)),
                    Outcome::Won(_) => format!("{:.1}s {}*", s.secs(), s.ch.stars(s.secs(), charge)),
                    Outcome::Draw => "draw".to_string(),
                    _ => format!("lost {:.0}s", s.secs()),
                };
                row.push_str(&format!(" {t}: {res:<10}"));
            }
            println!("{row}");
        }
    }

    /// How each chassis does with the same wiring: cargo test --release
    /// chassis_table -- --ignored --nocapture
    /// Armour plates across the nose (and then the sides) with the same
    /// wiring in each battle: `cargo test --release armour_table --
    /// --ignored --nocapture`.
    #[test]
    #[ignore]
    fn armour_table() {
        let cases: Vec<(&str, String)> = vec![("boiler-room", GUNNER.to_string()), ("laundry", BRAWLER.to_string()), ("laundry", GUNNER.to_string()), ("dome", BRAWLER.to_string()), ("dome", fighter(80, 5, 1.0, 0.0, 10.0))];
        let spots = [(0, 0, crate::hull::Face::N), (0, 0, crate::hull::Face::W), (0, 0, crate::hull::Face::E)];
        for (ch, src) in cases {
            let mut row = format!("{ch:<12} {:<10}", Design::from_text(&src).unwrap().name);
            for n in 0..=3 {
                let mut d = Design::from_text(&src).unwrap();
                let mut h = d.look();
                for &(_, _, face) in spots.iter().take(n) {
                    // the free spot on that side nearest its middle
                    let want = match face {
                        crate::hull::Face::N => crate::parts::Mount::Nose,
                        crate::hull::Face::E => crate::parts::Mount::Right,
                        crate::hull::Face::S => crate::parts::Mount::Tail,
                        crate::hull::Face::W => crate::parts::Mount::Left,
                    };
                    let mut best: Option<(i32, crate::hull::Placed)> = None;
                    for y in 0..crate::hull::PLATE_H {
                        for x in 0..crate::hull::PLATE_W {
                            let p = crate::hull::Placed { key: "armour", x, y, face, mirror: false, part: None };
                            if crate::hull::side_of(&p) != want || !h.fits(&p, None) {
                                continue;
                            }
                            let (w, hh) = p.size();
                            let d = if matches!(want, crate::parts::Mount::Left | crate::parts::Mount::Right) { (2 * y + hh - 26).abs() } else { (2 * x + w - 39).abs() };
                            if best.as_ref().is_none_or(|b| d < b.0) {
                                best = Some((d, p));
                            }
                        }
                    }
                    if let Some((_, p)) = best {
                        h.pieces.push(p);
                    }
                }
                let plates = h.pieces.iter().filter(|p| p.key == "armour").count();
                let cost = crate::stock::hull_cost(&h);
                d.hull = Some(h);
                let mut s = Sim::new(challenge::by_id(ch).unwrap(), d);
                s.run(u32::MAX);
                let res = match s.outcome {
                    Outcome::Won(_) => format!("won {:.0}% {}*", s.rovers[0].rover.charge, s.ch.stars(s.secs(), s.rovers[0].rover.charge)),
                    _ => "lost".to_string(),
                };
                row.push_str(&format!("  {plates}p {cost}cr: {res:<12}"));
            }
            println!("{row}");
        }
    }

    #[test]
    #[ignore]
    fn chassis_table() {
        let cases: Vec<(&str, String)> = vec![
            ("ring-hall", crate::design::STARTER.to_string()),
            ("ring-hall", RACER.to_string()),
            ("long-window", RACER.to_string()),
            ("cold-stores", FOLLOWER.to_string()),
            ("puck", crate::design::STARTER.replace("value 60", "value 100")),
            ("boiler-room", GUNNER.to_string()),
            ("laundry", BRAWLER.to_string()),
            ("dome", fighter(80, 5, 1.0, 0.0, 10.0)),
        ];
        for (ch, src) in cases {
            let mut row = format!("{ch:<12} {:<10}", Design::from_text(&src).unwrap().name);
            for c in crate::hull::CHASSIS_KINDS.iter() {
                let mut d = Design::from_text(&src).unwrap();
                let mut h = d.look();
                h.set_chassis(c, &d);
                d.hull = Some(h);
                let mut s = Sim::new(challenge::by_id(ch).unwrap(), d);
                s.run(u32::MAX);
                let res = match s.outcome {
                    Outcome::Won(_) => format!("won {:.1}s {}*", s.secs(), s.ch.stars(s.secs(), s.rovers[0].rover.charge)),
                    _ => "lost".to_string(),
                };
                row.push_str(&format!("  {}: {res:<16}", c.name));
            }
            println!("{row}");
        }
    }

    #[test]
    fn the_battle_ladder() {
        // a plain gunner beats Sprocket and nobody else
        assert!(won(&run("boiler-room", GUNNER)));
        assert!(!won(&run("laundry", GUNNER)));
        assert!(!won(&run("dome", GUNNER)));
        // a lobber as well beats Kettle, but not Nightjar
        assert!(won(&run("laundry", BRAWLER)));
        assert!(!won(&run("dome", BRAWLER)));
        // Homer, unarmed, beats nobody
        assert!(!won(&run("boiler-room", crate::design::STARTER)));
    }

    /// Retuning after a physics change: CH=dome cargo test --release
    /// search_fighter -- --ignored --nocapture lists three-star fighters.
    #[test]
    #[ignore]
    fn search_fighter() {
        let ch = std::env::var("CH").unwrap_or("boiler-room".into());
        for p in [60, 70, 80, 90, 100] {
            for g in [2, 3, 4, 5, 6] {
                for far in [0.0, 1.0, 2.0, 3.0, 4.0] {
                    for near in [0.0, 1.0, 2.0] {
                        for aim in [6.0, 8.0, 10.0, 14.0] {
                            let s = run(&ch, &fighter(p, g, far, near, aim));
                            if won(&s) && s.ch.stars(s.secs(), s.rovers[0].rover.charge) == 3 {
                                println!("{p} {g} {far} {near} {aim}: {}", s.rovers[0].rover.charge);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn three_stars_in_every_battle() {
        // carrying a turret and a mortar, the fighter is heavier than a bare
        // Mule (0.6.0): a notch less power and gyro for the boiler room
        for (ch, rover) in [("boiler-room", fighter(90, 2, 3.0, 0.0, 10.0)), ("laundry", fighter(100, 4, 3.0, 0.0, 10.0)), ("dome", fighter(80, 5, 1.0, 0.0, 10.0))] {
            let s = run(ch, &rover);
            assert!(won(&s), "{ch} {:?}", s.outcome);
            let charge = s.rovers[0].rover.charge;
            assert_eq!(s.ch.stars(s.secs(), charge), 3, "{ch}: {charge} left");
        }
    }

    /// Stars for this rover in this challenge, 0 when it does not win.
    fn stars_of(ch: &str, d: Design) -> u8 {
        let mut s = Sim::new(challenge::by_id(ch).unwrap(), d);
        s.run(u32::MAX);
        if won(&s) { s.ch.stars(s.secs(), s.rovers[0].rover.charge) } else { 0 }
    }

    #[test]
    fn the_ladder_outside() {
        let homer = crate::design::STARTER;
        let brute = homer.replace("value 60", "value 100").replace("gyro at 34 14 value 2", "gyro at 34 14 value 4");
        // the first night outside lets Homer round, and the right gear
        // for snow earns the stars
        assert_eq!(stars_of("landing-field", on_gear(homer, "tread")), 1);
        assert_eq!(stars_of("landing-field", on_gear(&brute, "tread")), 2);
        assert_eq!(stars_of("landing-field", on_gear(&brute, "pods")), 3);
        // Blixt beats Homer; more power beats Blixt; studs do it well
        assert_eq!(stars_of("mirror", on_gear(homer, "tread")), 0);
        assert_eq!(stars_of("mirror", on_gear(&brute, "tread")), 2);
        assert_eq!(stars_of("mirror", on_gear(&brute, "studs")), 3);
        // the ridge: treads grind through, legs walk it, wheels never do
        assert_eq!(stars_of("ridge", on_gear(FOLLOWER, "tread")), 1);
        assert_eq!(stars_of("ridge", on_gear(FOLLOWER, "legs")), 3);
        assert_eq!(stars_of("ridge", on_gear(FOLLOWER, "wheels")), 0);
        // Walrus: weight and something that holds on glaze
        assert_eq!(stars_of("plug", on_gear(&brute, "tread")), 0);
        assert_eq!(stars_of("plug", shover(100, 2, 2, "spider", 1)), 3);
        // Echo: aiming matters, and so do the feet
        assert_eq!(stars_of("dish-farm", on_gear(GUNNER, "tread")), 0);
        assert_eq!(stars_of("dish-farm", on_gear(&fighter(80, 5, 1.0, 0.0, 10.0), "tread")), 1);
        assert_eq!(stars_of("dish-farm", on_gear(&fighter(80, 5, 1.0, 0.0, 10.0), "studs")), 3);
        // Marmande beats plain power on treads, not on pods
        assert_eq!(stars_of("long-way-home", on_gear(&brute, "tread")), 0);
        assert_eq!(stars_of("long-way-home", shover(100, 2, 0, "pods", 0)), 3);
    }

    #[test]
    fn the_sounder_hears_the_ground_ahead() {
        let mut s = Sim::new(challenge::by_id("plug").unwrap(), Design::from_text(crate::design::STARTER).unwrap());
        let put = |s: &mut Sim, x: f64, y: f64| (s.rovers[0].rover.x, s.rovers[0].rover.y) = (x, y);
        s.rovers[0].rover.h = rad(90.0);
        put(&mut s, 3.0, 7.5);
        let hear = |s: &mut Sim, mode, ahead| s.read(0, Kind::Sounder, Mount::Nose, mode, ahead);
        // on the glaze, the snow cap starts about 2.5 m on
        assert_eq!([0, 1, 2, 3].map(|m| hear(&mut s, m, 0.0)), [1.0, 0.0, 1.0, 0.0]);
        assert_eq!([0, 1, 2, 3].map(|m| hear(&mut s, m, 4.0)), [1.0, 1.0, 0.0, 0.0]);
        // in the station there is nothing to hear
        let mut s = Sim::new(0, Design::from_text(crate::design::STARTER).unwrap());
        assert_eq!(hear(&mut s, 0, 1.0), 0.0);
        assert!(crate::bot::readings(&mut s, 0).contains("\nground 0 ice 1 ice 2 ice\n"));
    }

    #[test]
    fn battles_repeat_exactly() {
        let a = run("dome", BRAWLER);
        let b = run("dome", BRAWLER);
        assert_eq!(a.tick, b.tick);
        assert_eq!(a.rovers[1].rover.charge.to_bits(), b.rovers[1].rover.charge.to_bits());
        assert_eq!(a.rovers[0].rover.x.to_bits(), b.rovers[0].rover.x.to_bits());
    }

    #[test]
    fn the_long_window_ladder() {
        let s = run("long-window", crate::design::STARTER);
        assert_eq!(s.ch.stars(s.secs(), 100.0), 1, "Homer {:.1}", s.secs());
        let brute = crate::design::STARTER.replace("value 60", "value 100").replace("gyro at 34 14 value 2", "gyro at 34 14 value 4");
        let s = run("long-window", &brute);
        assert_eq!(s.ch.stars(s.secs(), 100.0), 2, "brute {:.1}", s.secs());
        let s = run("long-window", RACER);
        assert_eq!(s.ch.stars(s.secs(), 100.0), 3, "racer {:.1}", s.secs());
    }

    #[test]
    fn same_rover_same_run() {
        let a = run("ring-hall", RACER);
        let b = run("ring-hall", RACER);
        assert_eq!(a.tick, b.tick);
        let (ra, rb) = (&a.rovers[0].rover, &b.rovers[0].rover);
        assert_eq!((ra.x.to_bits(), ra.y.to_bits(), ra.h.to_bits()), (rb.x.to_bits(), rb.y.to_bits(), rb.h.to_bits()));
    }

    #[test]
    fn starter_finishes_the_race() {
        let s = run("ring-hall", crate::design::STARTER);
        assert!(matches!(s.outcome, Outcome::Won(_)), "{:?} at {:.1} s, cp {}", s.outcome, s.secs(), s.rovers[0].rover.next_cp);
        assert_eq!(s.ch.stars(s.secs(), s.rovers[0].rover.charge), 1, "Homer leaves room to improve");
        eprintln!("starter race {:.1} s", s.secs());
    }

    #[test]
    fn raw_power_earns_two_stars_not_three() {
        let brute = crate::design::STARTER.replace("value 60", "value 100").replace("gyro at 34 14 value 2", "gyro at 34 14 value 4");
        let s = run("ring-hall", &brute);
        assert!(matches!(s.outcome, Outcome::Won(_)));
        assert_eq!(s.ch.stars(s.secs(), s.rovers[0].rover.charge), 2, "{:.1} s", s.secs());
    }

    #[test]
    fn racer_beats_par() {
        let s = run("ring-hall", RACER);
        assert!(matches!(s.outcome, Outcome::Won(_)), "{:?} cp {}", s.outcome, s.rovers[0].rover.next_cp);
        assert_eq!(s.ch.stars(s.secs(), s.rovers[0].rover.charge), 3, "three stars are reachable");
        eprintln!("racer race {:.1} s", s.secs());
    }

    #[test]
    fn maze_can_be_solved() {
        let s = run("cold-stores", FOLLOWER);
        let r = &s.rovers[0].rover;
        assert!(matches!(s.outcome, Outcome::Won(_)), "{:?} at ({:.1},{:.1})", s.outcome, r.x, r.y);
        assert_eq!(s.ch.stars(s.secs(), s.rovers[0].rover.charge), 3, "three stars are reachable");
        eprintln!("follower maze {:.1} s", s.secs());
    }

    #[test]
    fn starter_loses_the_puck_and_a_stronger_rover_wins() {
        let s = run("puck", crate::design::STARTER);
        assert!(!matches!(s.outcome, Outcome::Won(_)), "{:?}", s.outcome);
        let strong = crate::design::STARTER.replace("value 60", "value 100").replace("gyro at 34 14 value 2", "gyro at 34 14 value 4");
        let s = run("puck", &strong);
        assert!(matches!(s.outcome, Outcome::Won(_)), "{:?}", s.outcome);
        assert_eq!(s.ch.stars(s.secs(), s.rovers[0].rover.charge), 3, "three stars are reachable");
        eprintln!("strong puck {:.1} s", s.secs());
    }
}

#[cfg(test)]
mod trace {
    use super::*;
    #[test]
    #[ignore]
    fn trace_maze() {
        let src = std::fs::read_to_string(std::env::var("ROVER").unwrap()).unwrap();
        let ch = std::env::var("CH").unwrap_or("cold-stores".into());
        let mut s = Sim::new(challenge::by_id(&ch).unwrap(), Design::from_text(&src).unwrap());
        for t in 0..u32::MAX {
            if s.outcome != Outcome::Running { break; }
            s.step();
            if t % 30 == 0 && std::env::var("QUIET").is_err() {
                let r = &s.rovers[0].rover;
                eprintln!("{:6.1}s ({:5.2},{:5.2}) h {:5.0} v {:4.2} drive {:?} out {:?}", s.secs(), r.x, r.y, r.heading_deg(), r.speed(), r.drive, s.rovers[0].brain.out);
            }
        }
        let charges: Vec<String> = s.rovers.iter().map(|e| format!("{} {:.0}", e.design.name, e.rover.charge)).collect();
        eprintln!("{:?} {:.1} {}", s.outcome, s.secs(), charges.join(" / "));
    }
}
