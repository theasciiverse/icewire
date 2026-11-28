//! A rover's body: pieces from the library placed on a plate, and paint.
//!
//! The plate is the rover seen from above, nose up, drawn large in glyphs:
//! the editor shows it as it is, and the arena draws a small version of
//! it at any angle. Every piece is a stamp of glyphs; a part that needs a
//! body (a sensor, a track, the gyro, a weapon) is embodied by a piece.
//! Paint is the background colour under the glyphs. The sim never reads
//! paint or decoration.

use crate::design::Design;
use crate::parts::{Kind, Mount};

/// Plate size in cells.
pub const PLATE_W: i32 = 39;
pub const PLATE_H: i32 = 26;
/// The rover's middle on the plate: the centre of column 19, between rows
/// 12 and 13. The treads span columns 3 to 35 and rows 5 to 20.
pub const MID_X: f64 = 19.5;
pub const MID_Y: f64 = 13.0;
/// Metres per cell across and per row down: 33 cells and 16 rows are the
/// Mule's 0.7 m, so a cell is about half as wide as it is tall, as on
/// screen.
pub const CELL_M: f64 = 0.7 / 33.0;
pub const ROW_M: f64 = 0.7 / 16.0;

/// A plate position (in cells, fractions allowed) in the rover's own
/// metres: x to its right, y forward.
pub fn to_local(x: f64, y: f64) -> (f64, f64) {
    ((x - MID_X) * CELL_M, (MID_Y - y) * ROW_M)
}

/// What colour a piece's glyphs are drawn in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ink {
    Tread,
    Wheel,
    Hull,
    Rivet,
    Gun,
    Eye,
    Sensor,
    Radar,
    Lobber,
    Drive,
    Fin,
    Light,
    Headlight,
    Aerial,
}

/// Which way a piece points, for pieces drawn differently on each side.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    N,
    E,
    S,
    W,
}

impl Face {
    pub fn key(self) -> &'static str {
        match self {
            Face::N => "n",
            Face::E => "e",
            Face::S => "s",
            Face::W => "w",
        }
    }

    pub fn parse(s: &str) -> Option<Face> {
        [Face::N, Face::E, Face::S, Face::W].into_iter().find(|f| f.key() == s)
    }

    fn index(self) -> usize {
        self as usize
    }

    /// The side of the rover a mount puts a piece on.
    pub fn of(m: Mount) -> Face {
        match m {
            Mount::Nose | Mount::All => Face::N,
            Mount::Right => Face::E,
            Mount::Tail => Face::S,
            Mount::Left => Face::W,
        }
    }
}

/// Paint colours.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Colour {
    Ice,
    Blue,
    Navy,
    Amber,
    Rust,
    Red,
    Green,
    Olive,
    Slate,
    Grey,
    White,
    Black,
}

pub const COLOURS: [Colour; 12] = [
    Colour::Ice,
    Colour::Blue,
    Colour::Navy,
    Colour::Amber,
    Colour::Rust,
    Colour::Red,
    Colour::Green,
    Colour::Olive,
    Colour::Slate,
    Colour::Grey,
    Colour::White,
    Colour::Black,
];

impl Ink {
    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Ink::Tread => (120, 130, 140),
            Ink::Wheel => (175, 180, 185),
            Ink::Hull => (190, 215, 230),
            Ink::Rivet => (120, 150, 170),
            Ink::Gun => (235, 235, 235),
            Ink::Eye => (120, 230, 255),
            Ink::Sensor => (215, 200, 150),
            Ink::Radar => (230, 230, 180),
            Ink::Lobber => (240, 200, 120),
            Ink::Drive => (170, 190, 255),
            Ink::Fin => (220, 80, 60),
            Ink::Light => (255, 80, 60),
            Ink::Headlight => (255, 240, 190),
            Ink::Aerial => (190, 215, 230),
        }
    }
}

impl Colour {
    pub fn key(self) -> &'static str {
        match self {
            Colour::Ice => "ice",
            Colour::Blue => "blue",
            Colour::Navy => "navy",
            Colour::Amber => "amber",
            Colour::Rust => "rust",
            Colour::Red => "red",
            Colour::Green => "green",
            Colour::Olive => "olive",
            Colour::Slate => "slate",
            Colour::Grey => "grey",
            Colour::White => "white",
            Colour::Black => "black",
        }
    }

    pub fn parse(s: &str) -> Option<Colour> {
        COLOURS.into_iter().find(|c| c.key() == s)
    }

    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Colour::Ice => (120, 160, 185),
            Colour::Blue => (35, 80, 120),
            Colour::Navy => (20, 40, 70),
            Colour::Amber => (200, 145, 30),
            Colour::Rust => (140, 70, 40),
            Colour::Red => (150, 40, 35),
            Colour::Green => (45, 105, 70),
            Colour::Olive => (95, 100, 50),
            Colour::Slate => (70, 80, 95),
            Colour::Grey => (110, 115, 120),
            Colour::White => (200, 205, 210),
            Colour::Black => (15, 18, 22),
        }
    }
}

/// One piece in the library.
pub struct Piece {
    pub key: &'static str,
    pub name: &'static str,
    /// The parts this piece can be the body of; empty for decoration.
    pub body_of: &'static [Kind],
    pub ink: Ink,
    /// Glyphs drawn in another ink (a tread's wheels, a hull's rivets).
    pub accent: Option<(&'static str, Ink)>,
    /// The stamp facing up (nose up); then facing right, down and left for
    /// pieces that point somewhere. '.' is see-through.
    pub stamps: &'static [&'static [&'static str]],
    /// A piece other pieces sit on (the hull plate itself).
    pub base: bool,
    /// How the small arena version draws it.
    pub arena: Arena,
}

/// How a piece is drawn in the arena, small and at any angle.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Arena {
    /// The outline of its stamp, in Braille.
    Outline,
    /// Its outline over its cells filled in a dark tone of its ink.
    Panel,
    /// A Braille line along its stamp's longer side.
    Line,
    /// One glyph at its middle.
    Glyph(char),
    /// A barrel: a line from the top of the stamp down to its first '●',
    /// with this glyph on the '●'.
    Barrel(char),
    /// Its cells become paint in its ink's colour.
    Fill,
    /// Not drawn in the arena (inside the hull, too small to see).
    Nothing,
}

pub static LIBRARY: &[Piece] = &[
    Piece {
        key: "hull",
        name: "Mule hull",
        body_of: &[],
        ink: Ink::Hull,
        accent: Some(("·", Ink::Rivet)),
        stamps: &[&[
            "╭─────────────────────╮",
            "│·...................·│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│.....................│",
            "│·...................·│",
            "╰─────────────────────╯",
        ]],
        base: true,
        arena: Arena::Outline,
    },
    Piece {
        key: "tread",
        name: "Tread",
        body_of: &[Kind::TrackLeft, Kind::TrackRight],
        ink: Ink::Tread,
        accent: Some(("(●)", Ink::Wheel)),
        stamps: &[&[
            "╓───╖", "║▚▚▚║", "╟(●)╢", "║▞▞▞║", "║▚▚▚║", "╟(●)╢", "║▞▞▞║", "║▚▚▚║", "╟(●)╢", "║▞▞▞║", "║▚▚▚║", "╟(●)╢", "║▞▞▞║", "║▚▚▚║",
            "╟(●)╢", "╙───╜",
        ]],
        base: false,
        arena: Arena::Panel,
    },
    Piece {
        key: "gun",
        name: "Pellet turret",
        body_of: &[Kind::PelletGun],
        ink: Ink::Gun,
        accent: None,
        stamps: &[&[
            "....║....",
            "....║....",
            "....║....",
            "....║....",
            "....║....",
            "....║....",
            "....║....",
            "..┌─╨─┐..",
            "╭─┤ ● ├─╮",
            "╰─┤   ├─╯",
            "..└───┘..",
        ]],
        base: false,
        arena: Arena::Barrel('╬'),
    },
    Piece {
        key: "lobber",
        name: "Slush mortar",
        body_of: &[Kind::Lobber],
        ink: Ink::Lobber,
        accent: None,
        stamps: &[&["┌───┐", "│ ◉ │", "└─┬─┘"]],
        base: false,
        arena: Arena::Glyph('@'),
    },
    Piece {
        key: "eye",
        name: "Ranger eye",
        body_of: &[Kind::Ranger],
        ink: Ink::Eye,
        accent: None,
        stamps: &[&["╭o╮"], &["╮", "o", "╯"], &["╰o╯"], &["╭", "o", "╰"]],
        base: false,
        arena: Arena::Glyph('o'),
    },
    Piece {
        key: "whisker",
        name: "Whisker",
        body_of: &[Kind::Whisker],
        ink: Ink::Sensor,
        accent: None,
        stamps: &[&["╷", "│"], &["──╴"], &["│", "╵"], &["╶──"]],
        base: false,
        arena: Arena::Line,
    },
    Piece {
        key: "bumper",
        name: "Bumper bar",
        body_of: &[Kind::Bumper],
        ink: Ink::Sensor,
        accent: None,
        stamps: &[
            &["▄▄▄▄▄▄▄▄▄▄▄.▄▄▄▄▄▄▄▄▄▄▄"],
            &["▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌", "▌"],
            &["▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀"],
            &["▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐", "▐"],
        ],
        base: false,
        arena: Arena::Line,
    },
    Piece {
        key: "bumper-ring",
        name: "Bumper ring",
        body_of: &[Kind::Bumper],
        ink: Ink::Sensor,
        accent: None,
        stamps: &[&[
            ".▗▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄.▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▖.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▐...............................▌.",
            ".▝▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▘.",
        ]],
        base: false,
        arena: Arena::Outline,
    },
    Piece {
        key: "radar",
        name: "Radar dish",
        body_of: &[Kind::Radar],
        ink: Ink::Radar,
        accent: None,
        stamps: &[&["╭───╮", "(╳╳╳)", "╰─┬─╯", "..╨.."]],
        base: false,
        arena: Arena::Glyph('¤'),
    },
    Piece {
        key: "compass",
        name: "Compass",
        body_of: &[Kind::Compass],
        ink: Ink::Sensor,
        accent: None,
        stamps: &[&["╭─╮", "│↑│", "╰─╯"]],
        base: false,
        arena: Arena::Nothing,
    },
    Piece {
        key: "gauge",
        name: "Charge gauge",
        body_of: &[Kind::Gauge],
        ink: Ink::Sensor,
        accent: None,
        stamps: &[&["┌─┐", "│▮│", "└─┘"]],
        base: false,
        arena: Arena::Nothing,
    },
    Piece {
        key: "gyro",
        name: "Gyro",
        body_of: &[Kind::Gyro],
        ink: Ink::Drive,
        accent: None,
        stamps: &[&["╭─╮", "│◎│", "╰─╯"]],
        base: false,
        arena: Arena::Nothing,
    },
    Piece {
        key: "taillight",
        name: "Tail light",
        body_of: &[],
        ink: Ink::Light,
        accent: None,
        stamps: &[&["▄▄▄", "▀▀▀"]],
        base: false,
        arena: Arena::Fill,
    },
    Piece {
        key: "headlight",
        name: "Headlight",
        body_of: &[],
        ink: Ink::Headlight,
        accent: None,
        stamps: &[&["▄▄▄", "▀▀▀"]],
        base: false,
        arena: Arena::Fill,
    },
    Piece {
        key: "fin",
        name: "Fin",
        body_of: &[],
        ink: Ink::Fin,
        accent: None,
        stamps: &[&["◢", "█"]],
        base: false,
        arena: Arena::Fill,
    },
    Piece {
        key: "aerial",
        name: "Aerial",
        body_of: &[],
        ink: Ink::Aerial,
        accent: None,
        stamps: &[&["╷", "│", "│", "┴"]],
        base: false,
        arena: Arena::Line,
    },
];

pub fn piece(key: &str) -> Option<&'static Piece> {
    LIBRARY.iter().find(|p| p.key == key)
}

/// Mirrors one glyph left to right.
fn mirror_glyph(c: char) -> char {
    const PAIRS: &[(char, char)] = &[
        ('[', ']'),
        ('(', ')'),
        ('<', '>'),
        ('/', '\\'),
        ('╱', '╲'),
        ('▌', '▐'),
        ('▖', '▗'),
        ('▘', '▝'),
        ('▛', '▜'),
        ('▙', '▟'),
        ('▚', '▞'),
        ('◢', '◣'),
        ('◤', '◥'),
        ('┌', '┐'),
        ('└', '┘'),
        ('╔', '╗'),
        ('╚', '╝'),
        ('╓', '╖'),
        ('╙', '╜'),
        ('╒', '╕'),
        ('╘', '╛'),
        ('├', '┤'),
        ('╠', '╣'),
        ('╟', '╢'),
        ('╞', '╡'),
        ('╭', '╮'),
        ('╰', '╯'),
        ('╴', '╶'),
    ];
    for &(a, b) in PAIRS {
        if c == a {
            return b;
        }
        if c == b {
            return a;
        }
    }
    c
}

/// A stamp flipped left to right, glyphs swapped to match.
pub fn mirror(stamp: &[String]) -> Vec<String> {
    stamp.iter().map(|r| r.chars().rev().map(mirror_glyph).collect()).collect()
}

/// A piece placed on the plate.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub key: &'static str,
    /// Top left of its stamp, in plate cells.
    pub x: i32,
    pub y: i32,
    pub face: Face,
    pub mirror: bool,
    /// The bench part this piece is the body of.
    pub part: Option<u32>,
}

impl Placed {
    pub fn piece(&self) -> &'static Piece {
        piece(self.key).expect("placed pieces come from the library")
    }

    /// The stamp as drawn: the side it faces, mirrored if asked.
    pub fn stamp(&self) -> Vec<String> {
        let p = self.piece();
        let s = p.stamps.get(self.face.index()).unwrap_or(&p.stamps[0]);
        let s: Vec<String> = s.iter().map(|r| r.to_string()).collect();
        if self.mirror { mirror(&s) } else { s }
    }

    /// The cells it covers (see-through cells left out).
    pub fn cells(&self) -> Vec<(i32, i32, char)> {
        let mut out = Vec::new();
        for (dy, row) in self.stamp().iter().enumerate() {
            for (dx, c) in row.chars().enumerate() {
                if c != '.' {
                    out.push((self.x + dx as i32, self.y + dy as i32, c));
                }
            }
        }
        out
    }

    /// Width and height of its stamp.
    pub fn size(&self) -> (i32, i32) {
        let s = self.stamp();
        (s.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32, s.len() as i32)
    }
}

/// A rectangle of paint, corners inclusive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub colour: Colour,
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

/// One cell of the plate as drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub ink: Option<Ink>,
    pub paint: Option<Colour>,
    /// Which placed piece drew it.
    pub piece: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Hull {
    pub pieces: Vec<Placed>,
    pub paint: Vec<Paint>,
}

impl Hull {
    /// The plate as drawn: paint, then pieces in order, later on top.
    pub fn cells(&self) -> Vec<Cell> {
        let mut out = vec![Cell { ch: ' ', ink: None, paint: None, piece: None }; (PLATE_W * PLATE_H) as usize];
        for p in &self.paint {
            for y in p.y0.max(0)..=p.y1.min(PLATE_H - 1) {
                for x in p.x0.max(0)..=p.x1.min(PLATE_W - 1) {
                    out[(y * PLATE_W + x) as usize].paint = Some(p.colour);
                }
            }
        }
        for (i, pl) in self.pieces.iter().enumerate() {
            let pc = pl.piece();
            for (x, y, c) in pl.cells() {
                if x < 0 || y < 0 || x >= PLATE_W || y >= PLATE_H {
                    continue;
                }
                let ink = match pc.accent {
                    Some((chars, ink)) if chars.contains(c) => ink,
                    _ => pc.ink,
                };
                let cell = &mut out[(y * PLATE_W + x) as usize];
                cell.ch = c;
                cell.ink = Some(ink);
                cell.piece = Some(i);
            }
        }
        out
    }

    /// Would `p` sit on the plate without covering another piece (bases
    /// aside)? `skip` is a piece to ignore, the one being moved.
    pub fn fits(&self, p: &Placed, skip: Option<usize>) -> bool {
        let (w, h) = p.size();
        if p.x < 0 || p.y < 0 || p.x + w > PLATE_W || p.y + h > PLATE_H {
            return false;
        }
        if p.piece().base {
            return true;
        }
        let mine: std::collections::HashSet<(i32, i32)> = p.cells().into_iter().map(|(x, y, _)| (x, y)).collect();
        self.pieces.iter().enumerate().filter(|(i, o)| Some(*i) != skip && !o.piece().base).all(|(_, o)| o.cells().iter().all(|(x, y, _)| !mine.contains(&(*x, *y))))
    }

    /// The piece embodying part `id`.
    #[cfg(test)]
    pub fn body_of(&self, id: u32) -> Option<&Placed> {
        self.pieces.iter().find(|p| p.part == Some(id))
    }

    /// The plate lines of the rover file.
    pub fn to_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        for p in &self.paint {
            out.push(format!("paint {} {} {} {} {}", p.colour.key(), p.x0, p.y0, p.x1, p.y1));
        }
        for p in &self.pieces {
            let mut s = format!("piece {} at {} {}", p.key, p.x, p.y);
            if p.face != Face::N {
                s.push_str(&format!(" face {}", p.face.key()));
            }
            if p.mirror {
                s.push_str(" mirror");
            }
            if let Some(id) = p.part {
                s.push_str(&format!(" part {id}"));
            }
            out.push(s);
        }
        out
    }

    /// Reads one `piece` or `paint` line (split into words).
    pub fn read_line(&mut self, w: &[&str]) -> Result<(), String> {
        let num = |s: &str, what: &str| s.parse::<i32>().map_err(|_| format!("bad {what}"));
        match w.first().copied() {
            Some("paint") => {
                if w.len() != 6 {
                    return Err("paint <colour> <x0> <y0> <x1> <y1>".into());
                }
                let colour = Colour::parse(w[1]).ok_or(format!("no colour called {}", w[1]))?;
                let (x0, y0, x1, y1) = (num(w[2], "x0")?, num(w[3], "y0")?, num(w[4], "x1")?, num(w[5], "y1")?);
                self.paint.push(Paint { colour, x0: x0.min(x1), y0: y0.min(y1), x1: x0.max(x1), y1: y0.max(y1) });
                Ok(())
            }
            Some("piece") => {
                if w.len() < 5 || w[2] != "at" {
                    return Err("piece <name> at <x> <y>".into());
                }
                let pc = piece(w[1]).ok_or(format!("no piece called {}", w[1]))?;
                let mut p = Placed { key: pc.key, x: num(w[3], "x")?, y: num(w[4], "y")?, face: Face::N, mirror: false, part: None };
                let mut i = 5;
                while i < w.len() {
                    match w[i] {
                        "mirror" => {
                            p.mirror = true;
                            i += 1;
                        }
                        "face" if i + 1 < w.len() => {
                            p.face = Face::parse(w[i + 1]).ok_or("bad face")?;
                            i += 2;
                        }
                        "part" if i + 1 < w.len() => {
                            p.part = Some(w[i + 1].parse().map_err(|_| "bad part id")?);
                            i += 2;
                        }
                        other => return Err(format!("unknown piece setting {other}")),
                    }
                }
                self.pieces.push(p);
                Ok(())
            }
            _ => Err("not a plate line".into()),
        }
    }

    /// A hull made from a rover's parts: the Mule's plate and treads, and a
    /// piece for every part that needs a body, placed where its mount says,
    /// symmetric where the parts are. Painted in a colour of its own.
    pub fn auto(d: &Design) -> Hull {
        let mut h = Hull::default();
        let (colour, stripe) = auto_colours(&d.name);
        h.paint.push(Paint { colour, x0: 8, y0: 6, x1: 30, y1: 20 });
        if let Some(c) = stripe {
            h.paint.push(Paint { colour: c, x0: 18, y0: 6, x1: 20, y1: 20 });
        }
        h.pieces.push(Placed { key: "hull", x: 8, y: 6, face: Face::N, mirror: false, part: None });
        // lights on the hull's edge, so every rover shows which way it faces
        for (key, y) in [("headlight", 6), ("taillight", 19)] {
            for x in [13, 23] {
                h.pieces.push(Placed { key, x, y, face: Face::N, mirror: false, part: None });
            }
        }
        let id_of = |k: Kind| d.parts.iter().find(|p| p.kind == k).map(|p| p.id);
        h.pieces.push(Placed { key: "tread", x: 3, y: 5, face: Face::N, mirror: false, part: id_of(Kind::TrackLeft) });
        h.pieces.push(Placed { key: "tread", x: 31, y: 5, face: Face::N, mirror: true, part: id_of(Kind::TrackRight) });
        // the order things are placed in: weapons first, then sensors on
        // the edges, then what sits inside
        let mut order: Vec<&crate::design::Part> = d.parts.iter().filter(|p| p.kind.needs_body() && !matches!(p.kind, Kind::TrackLeft | Kind::TrackRight)).collect();
        order.sort_by_key(|p| match p.kind {
            Kind::PelletGun => 0,
            Kind::Bumper => 1,
            Kind::Whisker => 2,
            Kind::Ranger => 3,
            Kind::Lobber => 4,
            Kind::Radar => 5,
            Kind::Compass => 6,
            Kind::Gauge => 7,
            Kind::Gyro => 8,
            _ => 9,
        });
        for part in order {
            let face = if part.kind.mounts().is_empty() { Face::N } else { Face::of(part.mount) };
            let key = match part.kind {
                Kind::Bumper if part.mount == Mount::All => "bumper-ring",
                Kind::Bumper => "bumper",
                Kind::Whisker => "whisker",
                Kind::Ranger => "eye",
                Kind::PelletGun => "gun",
                Kind::Lobber => "lobber",
                Kind::Radar => "radar",
                Kind::Compass => "compass",
                Kind::Gauge => "gauge",
                Kind::Gyro => "gyro",
                _ => continue,
            };
            let mut p = Placed { key, x: 0, y: 0, face, mirror: false, part: Some(part.id) };
            for (x, y) in spots(key, face) {
                p.x = x;
                p.y = y;
                if h.fits(&p, None) {
                    h.pieces.push(p.clone());
                    p.part = None;
                    break;
                }
            }
            if p.part.is_some() {
                // no preferred spot was free: the first free cell inside the hull
                'search: for y in 7..20 {
                    for x in 9..30 {
                        p.x = x;
                        p.y = y;
                        if h.fits(&p, None) {
                            h.pieces.push(p.clone());
                            break 'search;
                        }
                    }
                }
            }
        }
        h
    }
}

/// Where the automatic look tries to put a piece, best first.
fn spots(key: &str, face: Face) -> Vec<(i32, i32)> {
    match (key, face) {
        ("gun", _) => vec![(15, 0)],
        ("bumper", Face::N) => vec![(8, 5)],
        ("bumper", Face::S) => vec![(8, 21)],
        ("bumper", Face::W) => vec![(2, 5)],
        ("bumper", Face::E) => vec![(36, 5)],
        ("bumper-ring", _) => vec![(2, 4)],
        ("whisker", Face::N) => vec![(11, 4), (27, 4), (11, 3), (27, 3), (14, 4), (24, 4), (14, 3), (24, 3)],
        ("whisker", Face::S) => vec![(11, 21), (27, 21), (11, 22), (27, 22), (14, 21), (24, 21), (14, 22), (24, 22)],
        ("whisker", Face::W) => vec![(0, 9), (0, 15), (0, 12)],
        ("whisker", Face::E) => vec![(36, 9), (36, 15), (36, 12)],
        ("eye", Face::N) => vec![(10, 7), (26, 7), (13, 7), (23, 7)],
        ("eye", Face::S) => vec![(10, 19), (26, 19), (13, 19), (23, 19)],
        ("eye", Face::W) => vec![(9, 8), (9, 14), (9, 11)],
        ("eye", Face::E) => vec![(29, 8), (29, 14), (29, 11)],
        ("lobber", _) => vec![(17, 16)],
        ("radar", _) => vec![(10, 15), (24, 15)],
        ("compass", _) => vec![(25, 15), (11, 15)],
        ("gauge", _) => vec![(11, 10), (25, 10)],
        ("gyro", _) => vec![(25, 11), (11, 11)],
        _ => Vec::new(),
    }
}

/// The plate in true colour for a terminal, trailing blank rows and columns
/// trimmed (`icewire --look`).
pub fn ansi(h: &Hull) -> String {
    let cells = h.cells();
    let used = |x: i32, y: i32| {
        let c = cells[(y * PLATE_W + x) as usize];
        c.ch != ' ' || c.paint.is_some()
    };
    let top = (0..PLATE_H).find(|&y| (0..PLATE_W).any(|x| used(x, y))).unwrap_or(0);
    let bottom = (0..PLATE_H).rev().find(|&y| (0..PLATE_W).any(|x| used(x, y))).unwrap_or(0);
    let mut s = String::new();
    for y in top..=bottom {
        let right = (0..PLATE_W).rev().find(|&x| used(x, y)).map(|x| x + 1).unwrap_or(0);
        for x in 0..right {
            let c = cells[(y * PLATE_W + x) as usize];
            if let Some((r, g, b)) = c.ink.map(Ink::rgb) {
                s.push_str(&format!("\x1b[38;2;{r};{g};{b}m"));
            }
            if let Some((r, g, b)) = c.paint.map(Colour::rgb) {
                s.push_str(&format!("\x1b[48;2;{r};{g};{b}m"));
            }
            s.push(c.ch);
            s.push_str("\x1b[0m");
        }
        s.push('\n');
    }
    s
}

/// The small arena version of a hull, made once per run: paint per plate
/// cell, lines and glyphs in the rover's own metres (x right, y forward).
#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    pub paint: Vec<Option<(u8, u8, u8)>>,
    pub lines: Vec<SketchLine>,
    pub glyphs: Vec<(f64, f64, char, Ink)>,
    /// How far from the middle anything reaches, in metres.
    pub reach: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchLine {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub ink: Ink,
    /// A gun barrel: drawn as a glyph at the angles glyphs have.
    pub barrel: bool,
}

impl Sketch {
    pub fn of(h: &Hull) -> Sketch {
        let mut paint: Vec<Option<(u8, u8, u8)>> = vec![None; (PLATE_W * PLATE_H) as usize];
        for p in &h.paint {
            for y in p.y0.max(0)..=p.y1.min(PLATE_H - 1) {
                for x in p.x0.max(0)..=p.x1.min(PLATE_W - 1) {
                    paint[(y * PLATE_W + x) as usize] = Some(p.colour.rgb());
                }
            }
        }
        let mut lines = Vec::new();
        let mut glyphs = Vec::new();
        for pl in &h.pieces {
            let pc = pl.piece();
            let (w, ht) = pl.size();
            let (x0, y0, x1, y1) = (pl.x as f64, pl.y as f64, (pl.x + w) as f64, (pl.y + ht) as f64);
            let line = |a: (f64, f64), b: (f64, f64), barrel: bool| SketchLine { from: to_local(a.0, a.1), to: to_local(b.0, b.1), ink: pc.ink, barrel };
            if pc.arena == Arena::Panel {
                let (r, g, b) = pc.ink.rgb();
                for (x, y, _) in pl.cells() {
                    if (0..PLATE_W).contains(&x) && (0..PLATE_H).contains(&y) {
                        paint[(y * PLATE_W + x) as usize] = Some((r / 2, g / 2, b / 2));
                    }
                }
            }
            match pc.arena {
                Arena::Outline | Arena::Panel => {
                    // inset half a cell so the line runs through the edge glyphs
                    let (a, b, c, d) = (x0 + 0.5, y0 + 0.5, x1 - 0.5, y1 - 0.5);
                    lines.push(line((a, b), (c, b), false));
                    lines.push(line((c, b), (c, d), false));
                    lines.push(line((c, d), (a, d), false));
                    lines.push(line((a, d), (a, b), false));
                }
                Arena::Line => {
                    if w >= ht {
                        let ym = (y0 + y1) / 2.0;
                        lines.push(line((x0, ym), (x1, ym), false));
                    } else {
                        let xm = (x0 + x1) / 2.0;
                        lines.push(line((xm, y0), (xm, y1), false));
                    }
                }
                Arena::Glyph(c) => {
                    let (lx, ly) = to_local((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                    glyphs.push((lx, ly, c, pc.ink));
                }
                Arena::Barrel(c) => {
                    let stamp = pl.stamp();
                    let at = stamp.iter().enumerate().find_map(|(dy, r)| r.chars().position(|ch| ch == '●').map(|dx| (dx as f64 + 0.5, dy as f64 + 0.5)));
                    if let Some((dx, dy)) = at {
                        lines.push(line((x0 + dx, y0), (x0 + dx, y0 + dy - 1.0), true));
                        let (lx, ly) = to_local(x0 + dx, y0 + dy);
                        glyphs.push((lx, ly, c, pc.ink));
                    }
                }
                Arena::Fill => {
                    for (x, y, _) in pl.cells() {
                        if (0..PLATE_W).contains(&x) && (0..PLATE_H).contains(&y) {
                            paint[(y * PLATE_W + x) as usize] = Some(pc.ink.rgb());
                        }
                    }
                }
                Arena::Nothing => {}
            }
        }
        let mut reach: f64 = 0.0;
        for l in &lines {
            for (x, y) in [l.from, l.to] {
                reach = reach.max(x.hypot(y));
            }
        }
        for (i, c) in paint.iter().enumerate() {
            if c.is_some() {
                let (x, y) = to_local((i as i32 % PLATE_W) as f64 + 0.5, (i as i32 / PLATE_W) as f64 + 0.5);
                reach = reach.max(x.hypot(y));
            }
        }
        Sketch { paint, lines, glyphs, reach: reach + 0.05 }
    }

    /// The paint at a point in the rover's own metres.
    pub fn paint_at(&self, lx: f64, ly: f64) -> Option<(u8, u8, u8)> {
        let x = (MID_X + lx / CELL_M).floor() as i32;
        let y = (MID_Y - ly / ROW_M).floor() as i32;
        if (0..PLATE_W).contains(&x) && (0..PLATE_H).contains(&y) { self.paint[(y * PLATE_W + x) as usize] } else { None }
    }
}

/// What each piece is, one line each, for `icewire --look`.
pub fn legend(h: &Hull, d: &Design) -> String {
    let mut s = String::new();
    for p in &h.pieces {
        let pc = p.piece();
        if pc.base {
            continue;
        }
        let of = p.part.and_then(|id| d.part(id)).map(|q| format!(": part {} ({})", q.id, q.kind.name().to_lowercase())).unwrap_or_default();
        s.push_str(&format!("  {}{of}\n", pc.name));
    }
    s
}

/// Paint picked from a rover's name, so every rover has its own: a hull
/// colour, and on some a stripe down the middle.
fn auto_colours(name: &str) -> (Colour, Option<Colour>) {
    const PICK: [Colour; 8] = [Colour::Blue, Colour::Rust, Colour::Green, Colour::Olive, Colour::Slate, Colour::Red, Colour::Navy, Colour::Amber];
    const STRIPE: [Colour; 4] = [Colour::White, Colour::Amber, Colour::Grey, Colour::Ice];
    let h = name.bytes().fold(5381u32, |h, b| h.wrapping_mul(33) ^ b as u32);
    let main = PICK[(h % PICK.len() as u32) as usize];
    let stripe = STRIPE[((h >> 4) % STRIPE.len() as u32) as usize];
    (main, ((h >> 8) % 3 != 0 && stripe != main).then_some(stripe))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{self, Design};

    fn builtins() -> Vec<Design> {
        [design::STARTER, design::TUMBLER, design::SPROCKET, design::KETTLE, design::NIGHTJAR, design::SLEET, design::COMET]
            .into_iter()
            .map(|s| Design::from_text(s).unwrap())
            .collect()
    }

    /// The plate as text, for eyes.
    pub fn plate_text(h: &Hull) -> String {
        let cells = h.cells();
        let mut s = String::new();
        for y in 0..PLATE_H {
            let row: String = (0..PLATE_W).map(|x| cells[(y * PLATE_W + x) as usize].ch).collect();
            s.push_str(row.trim_end());
            s.push('\n');
        }
        s
    }

    #[test]
    fn stamps_are_rectangular() {
        for p in LIBRARY {
            for s in p.stamps {
                let w = s[0].chars().count();
                assert!(s.iter().all(|r| r.chars().count() == w), "{} has ragged rows", p.key);
            }
            assert!(p.stamps.len() == 1 || p.stamps.len() == 4, "{}: one stamp or four", p.key);
        }
    }

    #[test]
    fn mirroring_twice_is_the_same() {
        for p in LIBRARY {
            for s in p.stamps {
                let s: Vec<String> = s.iter().map(|r| r.to_string()).collect();
                assert_eq!(mirror(&mirror(&s)), s, "{}", p.key);
            }
        }
    }

    #[test]
    fn the_mule_is_symmetric() {
        // a gunner with nose eyes and a lobber, the gyro left out (it sits
        // to one side): everything mirrors about the middle column
        let mut d = Design::blank("Test");
        for _ in 0..2 {
            d.add(Kind::Ranger, 4, 4).unwrap();
        }
        d.add(Kind::PelletGun, 4, 4).unwrap();
        d.add(Kind::Lobber, 4, 4).unwrap();
        let mut h = Hull::auto(&d);
        h.pieces.retain(|p| p.key != "gyro");
        let cells = h.cells();
        for y in 0..PLATE_H {
            for x in 0..PLATE_W {
                let a = cells[(y * PLATE_W + x) as usize].ch;
                let b = cells[(y * PLATE_W + (PLATE_W - 1 - x)) as usize].ch;
                assert_eq!(mirror_glyph(a), b, "cell {x},{y}\n{}", plate_text(&h));
            }
        }
    }

    #[test]
    fn every_part_that_needs_a_body_gets_one() {
        for d in builtins() {
            let h = Hull::auto(&d);
            for p in d.parts.iter().filter(|p| p.kind.needs_body()) {
                let n = h.pieces.iter().filter(|q| q.part == Some(p.id)).count();
                assert_eq!(n, 1, "{}: part {} ({:?}) has {n} pieces\n{}", d.name, p.id, p.kind, plate_text(&h));
                let body = h.body_of(p.id).unwrap();
                assert!(body.piece().body_of.contains(&p.kind), "{}: {} cannot be a {:?}", d.name, body.key, p.kind);
            }
            for p in d.parts.iter().filter(|p| !p.kind.needs_body()) {
                assert!(h.body_of(p.id).is_none(), "{}: logic part {} got a piece", d.name, p.id);
            }
        }
    }

    #[test]
    fn pieces_never_overlap() {
        for d in builtins() {
            let h = Hull::auto(&d);
            for (i, p) in h.pieces.iter().enumerate() {
                assert!(h.fits(p, Some(i)), "{}: {} overlaps\n{}", d.name, p.key, plate_text(&h));
            }
        }
    }

    #[test]
    fn a_full_sensor_load_still_fits() {
        let mut d = Design::blank("Full");
        for (k, m) in [(Kind::Ranger, Mount::Nose), (Kind::Ranger, Mount::Nose), (Kind::Ranger, Mount::Left), (Kind::Ranger, Mount::Right), (Kind::Whisker, Mount::Left), (Kind::Whisker, Mount::Right), (Kind::Radar, Mount::Nose), (Kind::Compass, Mount::Nose)] {
            let id = d.add(k, 4, 4).unwrap();
            d.part_mut(id).unwrap().mount = m;
        }
        d.add(Kind::PelletGun, 4, 4).unwrap();
        d.add(Kind::Lobber, 4, 4).unwrap();
        let h = Hull::auto(&d);
        for p in d.parts.iter().filter(|p| p.kind.needs_body()) {
            assert!(h.body_of(p.id).is_some(), "part {:?} found no room\n{}", p.kind, plate_text(&h));
        }
    }

    #[test]
    fn plate_lines_round_trip() {
        for d in builtins() {
            let h = Hull::auto(&d);
            let mut back = Hull::default();
            for line in h.to_lines() {
                let w: Vec<&str> = line.split_whitespace().collect();
                back.read_line(&w).unwrap();
            }
            assert_eq!(back, h);
        }
    }

    #[test]
    fn a_saved_hull_survives_the_rover_file() {
        let mut d = Design::from_text(design::KETTLE).unwrap();
        let mut h = Hull::auto(&d);
        h.pieces.push(Placed { key: "fin", x: 8, y: 20, face: Face::N, mirror: true, part: None });
        h.paint.push(Paint { colour: Colour::Amber, x0: 18, y0: 7, x1: 20, y1: 19 });
        d.hull = Some(h);
        let text = d.to_text();
        assert!(text.contains(design::FORMAT_HULL));
        assert_eq!(Design::from_text(&text).unwrap(), d);
        // a rover without a hull is still written in the first format
        assert!(Design::from_text(design::KETTLE).unwrap().to_text().contains(design::FORMAT));
    }

    #[test]
    fn bad_links_are_refused() {
        let base = format!("{}\nname X\npart 1 ranger at 4 4 mount nose\npart 2 and at 20 4\n", design::FORMAT_HULL);
        assert!(Design::from_text(&format!("{base}piece eye at 10 7 part 1\n")).is_ok());
        assert!(Design::from_text(&format!("{base}piece eye at 10 7 part 9\n")).is_err(), "no part 9");
        assert!(Design::from_text(&format!("{base}piece gun at 15 0 part 1\n")).is_err(), "a turret is no ranger");
        assert!(Design::from_text(&format!("{base}piece eye at 10 7 part 1\npiece eye at 26 7 part 1\n")).is_err(), "two bodies");
        assert!(Design::from_text(&format!("{base}piece wing at 10 7\n")).is_err(), "no such piece");
    }

    #[test]
    fn show_the_builtins() {
        // cargo test show_the_builtins -- --nocapture
        for d in builtins() {
            println!("{}\n{}", d.name, plate_text(&Hull::auto(&d)));
        }
    }
}
