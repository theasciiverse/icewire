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
/// A kind of chassis: its base piece and where it and the tracks sit,
/// and how big and heavy it is. The Mule is the reference every other
/// number is measured against.
pub struct Chassis {
    pub name: &'static str,
    /// Its base piece's key.
    pub base: &'static str,
    /// Where the base piece sits (top left).
    pub at: (i32, i32),
    /// Where its left and right tracks sit (top left).
    pub tracks: [(i32, i32); 2],
    /// The disc it collides as, meters.
    pub radius: f64,
    /// The frame's own mass and turning inertia.
    pub mass: f64,
    pub inertia: f64,
    /// Its motors against the Mule's, sized so that each bare chassis on
    /// treads tops out at the same speed: a chassis is a choice of how much
    /// load it carries well, not a free gain.
    pub motor: f64,
    pub blurb: &'static str,
}

pub static CHASSIS_KINDS: [Chassis; 3] = [
    Chassis { name: "Mule", base: "hull", at: (8, 6), tracks: [(3, 5), (31, 5)], radius: crate::sim::RADIUS, mass: 20.0, inertia: 1.0, motor: 1.0, blurb: "the station's work rover: room for most things" },
    Chassis { name: "Skiff", base: "hull-skiff", at: (12, 7), tracks: [(7, 5), (27, 5)], radius: 0.29, mass: 13.0, inertia: 0.6, motor: 17.0 / 24.0, blurb: "narrow and light: quick to turn, small to hit, short of room, slowed most by heavy kit" },
    Chassis { name: "Hauler", base: "hull-hauler", at: (5, 4), tracks: [(0, 5), (34, 5)], radius: 0.42, mass: 30.0, inertia: 1.8, motor: 34.0 / 24.0, blurb: "wide and heavy: steady, hard to shove, room to spare, carries heavy kit best, easy to hit" },
];

/// The rover's middle on the plate: the centre of column 19, between rows
/// 12 and 13. The treads span columns 3 to 35 and rows 5 to 20.
pub const MID_X: f64 = 19.5;
pub const MID_Y: f64 = 13.0;
/// Meters per cell across and per row down: 33 cells and 16 rows are the
/// Mule's 0.7 m, so a cell is about half as wide as it is tall, as on
/// screen.
pub const CELL_M: f64 = 0.7 / 33.0;
pub const ROW_M: f64 = 0.7 / 16.0;

/// A plate position (in cells, fractions allowed) in the rover's own
/// meters: x to its right, y forward.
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
    Trim,
    Beacon,
    Armour,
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
            Ink::Trim => (150, 165, 180),
            Ink::Beacon => (255, 175, 40),
            Ink::Armour => (140, 150, 120),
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
        key: "hull-skiff",
        name: "Skiff hull",
        body_of: &[],
        ink: Ink::Hull,
        accent: Some(("·", Ink::Rivet)),
        stamps: &[&[
            "....╭─────╮....",
            "..╭─╯.....╰─╮..",
            "╭─╯.........╰─╮",
            "│·...........·│",
            "│.............│",
            "│.............│",
            "│.............│",
            "│.............│",
            "│.............│",
            "│.............│",
            "│.............│",
            "│·...........·│",
            "╰─────────────╯",
        ]],
        base: true,
        arena: Arena::Outline,
    },
    Piece {
        key: "hull-hauler",
        name: "Hauler hull",
        body_of: &[],
        ink: Ink::Hull,
        accent: Some(("·", Ink::Rivet)),
        stamps: &[&[
            "╔═══════════════════════════╗",
            "║·.........................·║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║...........................║",
            "║·.........................·║",
            "╚═══════════════════════════╝",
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
        key: "wheels",
        name: "Wheels",
        body_of: &[Kind::TrackLeft, Kind::TrackRight],
        ink: Ink::Tread,
        accent: Some(("▓", Ink::Wheel)),
        stamps: &[&[
            "╭───╮", "│▓▓▓│", "│▓▓▓│", "│▓▓▓│", "╰─┬─╯", "..│..", "╭─┴─╮", "│▓▓▓│", "│▓▓▓│", "╰─┬─╯", "..│..", "╭─┴─╮", "│▓▓▓│", "│▓▓▓│",
            "│▓▓▓│", "╰───╯",
        ]],
        base: false,
        arena: Arena::Panel,
    },
    Piece {
        key: "studs",
        name: "Studded wheels",
        body_of: &[Kind::TrackLeft, Kind::TrackRight],
        ink: Ink::Tread,
        accent: Some(("▓", Ink::Wheel)),
        stamps: &[&[
            "╭┴─┴╮", "┤▓▓▓├", "┤▓▓▓├", "┤▓▓▓├", "╰┬┬┬╯", "..│..", "╭┴┴┴╮", "┤▓▓▓├", "┤▓▓▓├", "╰┬┬┬╯", "..│..", "╭┴┴┴╮", "┤▓▓▓├", "┤▓▓▓├",
            "┤▓▓▓├", "╰┬─┬╯",
        ]],
        base: false,
        arena: Arena::Panel,
    },
    Piece {
        key: "skis",
        name: "Skis",
        body_of: &[Kind::TrackLeft, Kind::TrackRight],
        ink: Ink::Tread,
        accent: Some(("░", Ink::Wheel)),
        stamps: &[&[
            ".╭─╮.", ".│░│.", "╶┤░├╴", ".│░│.", ".│░│.", ".│░│.", ".│░│.", ".│░│.", ".│░│.", ".│░│.", ".│░│.", ".│░│.", ".│░│.", "╶┤░├╴",
            ".│░│.", ".╰─╯.",
        ]],
        base: false,
        arena: Arena::Panel,
    },
    Piece {
        key: "pods",
        name: "Track pods",
        body_of: &[Kind::TrackLeft, Kind::TrackRight],
        ink: Ink::Tread,
        accent: Some(("┬┴│", Ink::Trim)),
        stamps: &[&[
            "╓───╖", "║▚▚▚║", "║▞▞▞║", "║▚▚▚║", "║▞▞▞║", "╙─┬─╜", "..│..", "..│..", "..│..", "..│..", "╓─┴─╖", "║▚▚▚║", "║▞▞▞║", "║▚▚▚║",
            "║▞▞▞║", "╙───╜",
        ]],
        base: false,
        arena: Arena::Panel,
    },
    Piece {
        key: "legs",
        name: "Walker legs",
        body_of: &[Kind::TrackLeft, Kind::TrackRight],
        ink: Ink::Tread,
        accent: Some(("▄▖▀▘◙", Ink::Wheel)),
        stamps: &[&[
            "▄▖...", ".╲...", "..╲..", "...╲.", "....◙", "....║", "....║", "....║", "....║", "....║", "....║", "....◙", "...╱.", "..╱..",
            ".╱...", "▀▘...",
        ]],
        base: false,
        arena: Arena::Panel,
    },
    Piece {
        key: "spider",
        name: "Spider legs",
        body_of: &[Kind::TrackLeft, Kind::TrackRight],
        ink: Ink::Tread,
        accent: Some(("┃┓┫┛", Ink::Wheel)),
        stamps: &[&[
            "╲....", ".╲...", "..╲..", "...╲┓", "....┃", "╶───┫", "....┃", "....┃", "....┃", "....┃", "╶───┫", "....┃", "...╱┛", "..╱..",
            ".╱...", "╱....",
        ]],
        base: false,
        arena: Arena::Panel,
    },
    Piece {
        key: "hover",
        name: "Hover skirt",
        body_of: &[Kind::TrackLeft, Kind::TrackRight],
        ink: Ink::Tread,
        accent: Some(("(◎)", Ink::Wheel)),
        stamps: &[&[
            "╭───╮", "│▒▒▒│", "│▒▒▒│", "│(◎)│", "│▒▒▒│", "│▒▒▒│", "│▒▒▒│", "│▒▒▒│", "│▒▒▒│", "│▒▒▒│", "│▒▒▒│", "│▒▒▒│", "│(◎)│", "│▒▒▒│",
            "│▒▒▒│", "╰───╯",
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
        key: "cupola",
        name: "Pellet cupola",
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
            "..╭─╨─╮..",
            ".╭┤ ● ├╮.",
            ".╰┤   ├╯.",
            "..╰───╯..",
        ]],
        base: false,
        arena: Arena::Barrel('◘'),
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
        key: "lens",
        name: "Ranger lens",
        body_of: &[Kind::Ranger],
        ink: Ink::Eye,
        accent: None,
        stamps: &[&["┌◉┐"], &["┐", "◉", "┘"], &["└◉┘"], &["┌", "◉", "└"]],
        base: false,
        arena: Arena::Glyph('◉'),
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
        key: "mast",
        name: "Radar mast",
        body_of: &[Kind::Radar],
        ink: Ink::Radar,
        accent: None,
        stamps: &[&["╲│╱", "─◎─", "╱│╲"]],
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
        key: "sounder",
        name: "Sounder",
        body_of: &[Kind::Sounder],
        ink: Ink::Sensor,
        accent: None,
        stamps: &[&["╭─╮", "│≈│", "╰─╯"]],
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
        key: "hatch",
        name: "Hatch",
        body_of: &[],
        ink: Ink::Trim,
        accent: None,
        stamps: &[&["┌──┐", "│▒▒│", "└──┘"]],
        base: false,
        arena: Arena::Nothing,
    },
    Piece {
        key: "vent",
        name: "Vent",
        body_of: &[],
        ink: Ink::Trim,
        accent: None,
        stamps: &[&["≡≡≡"]],
        base: false,
        arena: Arena::Nothing,
    },
    Piece {
        key: "grille",
        name: "Grille",
        body_of: &[],
        ink: Ink::Trim,
        accent: None,
        stamps: &[&["╪╪╪╪╪"]],
        base: false,
        arena: Arena::Nothing,
    },
    Piece {
        key: "spotlight",
        name: "Spotlight",
        body_of: &[],
        ink: Ink::Headlight,
        accent: None,
        stamps: &[&["▗▖", "▝▘"]],
        base: false,
        arena: Arena::Fill,
    },
    Piece {
        key: "beacon",
        name: "Rooftop beacon",
        body_of: &[],
        ink: Ink::Beacon,
        accent: None,
        stamps: &[&["▄█▄", "▀▀▀"]],
        base: false,
        arena: Arena::Fill,
    },
    Piece {
        key: "spoiler",
        name: "Tail spoiler",
        body_of: &[],
        ink: Ink::Fin,
        accent: None,
        stamps: &[&["▄▄▄▄▄▄▄▄▄▄▄", "▀█▀▀▀▀▀▀▀█▀"]],
        base: false,
        arena: Arena::Fill,
    },
    Piece {
        key: "flag",
        name: "Pennant",
        body_of: &[],
        ink: Ink::Fin,
        accent: Some(("│┴", Ink::Aerial)),
        stamps: &[&["│◤", "│.", "│.", "┴."]],
        base: false,
        arena: Arena::Line,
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
    Piece {
        key: "armour",
        name: "Armour plate",
        body_of: &[],
        ink: Ink::Armour,
        accent: None,
        stamps: &[&["▓▓▓▓▓▓▓"], &["▓▓", "▓▓", "▓▓", "▓▓"], &["▓▓▓▓▓▓▓"], &["▓▓", "▓▓", "▓▓", "▓▓"]],
        base: false,
        arena: Arena::Fill,
    },
    Piece {
        key: "ballast",
        name: "Ballast block",
        body_of: &[],
        ink: Ink::Armour,
        accent: None,
        stamps: &[&["▣▣▣", "▣▣▣"]],
        base: false,
        arena: Arena::Nothing,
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
        ('┏', '┓'),
        ('┗', '┛'),
        ('┣', '┫'),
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
    /// A hand-drawn glyph's colour (then `ink` is None).
    pub mark: Option<Colour>,
    pub paint: Option<Colour>,
    /// Which placed piece drew it.
    pub piece: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Hull {
    pub pieces: Vec<Placed>,
    pub paint: Vec<Paint>,
    /// Glyphs drawn by hand on the plate, over the paint and under the
    /// pieces: names, numbers, art. The editor and garage show them; the
    /// arena is too small to.
    pub marks: Vec<Mark>,
}

/// One hand-drawn glyph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub x: i32,
    pub y: i32,
    pub ch: char,
    pub colour: Colour,
}

/// Paint schemes for the hull plate, in two colours.
pub const SCHEMES: [&str; 7] = ["solid", "centre stripe", "twin stripes", "nose band", "split", "chequer", "camouflage"];

/// Glyphs for drawing by hand that are hard to type.
pub const INK_GLYPHS: &[char] = &[
    '─', '│', '┌', '┐', '└', '┘', '├', '┤', '┬', '┴', '┼', '═', '║', '╔', '╗', '╚', '╝', '╱', '╲', '╳', '▀', '▄', '█', '▌', '▐', '░', '▒', '▓', '●', '○', '◆', '◇', '■', '□', '▲', '▼', '◀', '▶', '★', '☆', '♦', '♥', '♣', '♠', '•', '·', '°', '×', '≈', '∞',
];

impl Colour {
    /// The colour as a glyph's ink: the paint tone, lightened to read on
    /// any paint.
    pub fn ink(self) -> (u8, u8, u8) {
        let (r, g, b) = self.rgb();
        let up = |c: u8| ((c as u16 + 255) / 2) as u8;
        (up(r), up(g), up(b))
    }
}

impl Hull {
    /// The plate as drawn: paint, then pieces in order, later on top.
    pub fn cells(&self) -> Vec<Cell> {
        let mut out = vec![Cell { ch: ' ', ink: None, mark: None, paint: None, piece: None }; (PLATE_W * PLATE_H) as usize];
        for p in &self.paint {
            for y in p.y0.max(0)..=p.y1.min(PLATE_H - 1) {
                for x in p.x0.max(0)..=p.x1.min(PLATE_W - 1) {
                    out[(y * PLATE_W + x) as usize].paint = Some(p.colour);
                }
            }
        }
        for m in &self.marks {
            if (0..PLATE_W).contains(&m.x) && (0..PLATE_H).contains(&m.y) {
                let cell = &mut out[(m.y * PLATE_W + m.x) as usize];
                cell.ch = m.ch;
                cell.ink = None;
                cell.mark = Some(m.colour);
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
                cell.mark = None;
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

    /// Paints the hull plate in scheme `n` of SCHEMES, in colours a and b.
    pub fn scheme(&mut self, n: usize, a: Colour, b: Colour) {
        let mut g = self.paint_grid();
        let (x0, y0, x1, _) = base_rect(self.chassis());
        let mid = (x0 + x1) / 2;
        for (y, from, to) in self.base_spans() {
            for x in from..=to {
                let second = match n % SCHEMES.len() {
                    0 => false,
                    1 => (mid - 1..=mid + 1).contains(&x),
                    2 => (mid - 4..=mid - 3).contains(&x) || (mid + 3..=mid + 4).contains(&x),
                    3 => y <= y0 + 3,
                    4 => x > mid,
                    5 => ((x - x0) / 4 + (y - y0) / 2) % 2 == 1,
                    _ => {
                        // blotches, the same every time
                        let h = (x * 73 + y * 151 + (x / 3) * (y / 2) * 37) % 97;
                        let near = ((x / 3 * 31 + y / 2 * 17) % 5) < 2;
                        near && h % 3 != 0
                    }
                };
                g[(y * PLATE_W + x) as usize] = Some(if second { b } else { a });
            }
        }
        self.set_paint_grid(&g);
    }

    /// Draws a glyph by hand at a cell, or (None) rubs it out.
    pub fn set_mark(&mut self, x: i32, y: i32, m: Option<(char, Colour)>) {
        self.marks.retain(|k| (k.x, k.y) != (x, y));
        if let Some((ch, colour)) = m
            && (0..PLATE_W).contains(&x)
            && (0..PLATE_H).contains(&y)
            && !ch.is_whitespace()
        {
            self.marks.push(Mark { x, y, ch, colour });
        }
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
        for m in &self.marks {
            out.push(format!("mark {} {} {} {}", m.x, m.y, m.ch, m.colour.key()));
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
            Some("mark") => {
                if w.len() != 5 {
                    return Err("mark <x> <y> <glyph> <colour>".into());
                }
                let mut chars = w[3].chars();
                let ch = chars.next().filter(|c| !c.is_control() && chars.next().is_none()).ok_or("a mark is one glyph")?;
                let colour = Colour::parse(w[4]).ok_or(format!("no colour called {}", w[4]))?;
                self.set_mark(num(w[1], "x")?, num(w[2], "y")?, Some((ch, colour)));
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
        let c = &CHASSIS_KINDS[0];
        let (colour, stripe) = auto_colours(&d.name);
        let (_, y0, _, y1) = base_rect(c);
        let mut g = vec![None; (PLATE_W * PLATE_H) as usize];
        for (y, a, b) in base_spans(c) {
            for x in a..=b {
                g[(y * PLATE_W + x) as usize] = Some(colour);
            }
            if let Some(sc) = stripe {
                for x in 18..=20 {
                    g[(y * PLATE_W + x) as usize] = Some(sc);
                }
            }
        }
        h.set_paint_grid(&g);
        h.pieces.push(Placed { key: c.base, x: c.at.0, y: c.at.1, face: Face::N, mirror: false, part: None });
        // lights on the hull's edge, so every rover shows which way it faces
        for (key, y) in [("headlight", y0), ("taillight", y1 - 1)] {
            for x in [13, 23] {
                h.pieces.push(Placed { key, x, y, face: Face::N, mirror: false, part: None });
            }
        }
        let id_of = |k: Kind| d.parts.iter().find(|p| p.kind == k).map(|p| p.id);
        h.pieces.push(Placed { key: "tread", x: c.tracks[0].0, y: c.tracks[0].1, face: Face::N, mirror: false, part: id_of(Kind::TrackLeft) });
        h.pieces.push(Placed { key: "tread", x: c.tracks[1].0, y: c.tracks[1].1, face: Face::N, mirror: true, part: id_of(Kind::TrackRight) });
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
            Kind::Sounder => 9,
            _ => 10,
        });
        for part in order {
            if let Some(p) = h.suggest(part.kind, part.mount, Some(part.id)) {
                h.pieces.push(p);
            }
        }
        h
    }

    /// Its chassis, by its base piece (a Mule when it has none).
    pub fn chassis(&self) -> &'static Chassis {
        self.pieces.iter().find(|p| p.piece().base).and_then(|p| CHASSIS_KINDS.iter().find(|c| c.base == p.key)).unwrap_or(&CHASSIS_KINDS[0])
    }

    /// Where a body for a part of this kind and mount would go: its piece
    /// at the best free spot for its side, else the first free spot inside
    /// the hull. None if there is no room.
    pub fn suggest(&self, kind: Kind, mount: Mount, part: Option<u32>) -> Option<Placed> {
        let key = piece_for(kind, mount)?;
        let face = if kind.mounts().is_empty() { Face::N } else { Face::of(mount) };
        let mut p = Placed { key, x: 0, y: 0, face, mirror: false, part };
        let c = self.chassis();
        for (x, y) in spots(key, face, c) {
            p.x = x;
            p.y = y;
            if self.fits(&p, None) {
                return Some(p);
            }
        }
        let (x0, y0, x1, y1) = base_rect(c);
        self.free_spot(p, y0 + 1..y1, x0 + 1..x1)
    }

    /// Changes the chassis: the new base, the tracks moved to its spots,
    /// the hull's paint carried over to its shape, and every body that no
    /// longer fits placed again (or left waiting, when there is no room).
    /// Decoration that no longer fits comes off.
    pub fn set_chassis(&mut self, c: &'static Chassis, d: &Design) {
        let old = self.chassis();
        let (ox0, oy0, ox1, oy1) = base_rect(old);
        let g = self.paint_grid();
        let colour = g[(MID_Y as i32 * PLATE_W + MID_X as i32) as usize];
        // the old base's paint goes; the new base gets the colour its
        // middle had
        let mut g = g;
        for y in oy0..=oy1 {
            for x in ox0..=ox1 {
                g[(y * PLATE_W + x) as usize] = None;
            }
        }
        for (y, a, b) in base_spans(c) {
            for x in a..=b {
                g[(y * PLATE_W + x) as usize] = colour;
            }
        }
        self.set_paint_grid(&g);
        self.pieces.retain(|p| !p.piece().base);
        self.pieces.insert(0, Placed { key: c.base, x: c.at.0, y: c.at.1, face: Face::N, mirror: false, part: None });
        // tracks to their spots, left first
        let mut tracks: Vec<usize> = (0..self.pieces.len()).filter(|&i| self.pieces[i].piece().body_of.contains(&Kind::TrackLeft)).collect();
        tracks.sort_by_key(|&i| self.pieces[i].x);
        for (n, &i) in tracks.iter().take(2).enumerate() {
            (self.pieces[i].x, self.pieces[i].y) = c.tracks[n];
        }
        // everything else: kept where it still fits on the new hull,
        // else placed again (bodies) or taken off (decoration)
        let (x0, y0, x1, y1) = base_rect(c);
        let mut kept: Vec<Placed> = self.pieces.iter().filter(|p| p.piece().base || p.piece().body_of.contains(&Kind::TrackLeft)).cloned().collect();
        let rest: Vec<Placed> = self.pieces.iter().filter(|p| !(p.piece().base || p.piece().body_of.contains(&Kind::TrackLeft))).cloned().collect();
        self.pieces = kept.clone();
        let mut again = Vec::new();
        for p in rest {
            let (w, h) = p.size();
            let (mx, my) = (p.x + w / 2, p.y + h / 2);
            let near = mx >= x0 - 4 && mx <= x1 + 4 && my >= y0 - 4 && my <= y1 + 4;
            if near && self.fits(&p, None) {
                self.pieces.push(p);
            } else if p.part.is_some() {
                again.push(p);
            }
        }
        for p in again {
            let Some(part) = p.part.and_then(|id| d.part(id)) else { continue };
            if let Some(q) = self.suggest(part.kind, part.mount, Some(part.id)) {
                self.pieces.push(q);
            }
        }
        kept.clear();
        // the lights go to the new hull's front and back edges
        let had: Vec<&'static str> = self.pieces.iter().filter(|p| matches!(p.key, "headlight" | "taillight")).map(|p| p.key).collect();
        if !had.is_empty() {
            self.pieces.retain(|p| !matches!(p.key, "headlight" | "taillight"));
            for (key, y, x0, x1) in light_spots(c) {
                if !had.contains(&key) {
                    continue;
                }
                for x in [x0, x1] {
                    // a row or three further in when something sits there
                    let rows = if key == "headlight" { y..y + 4 } else { y..y + 1 };
                    if let Some(p) = rows.map(|y| Placed { key, x, y, face: Face::N, mirror: false, part: None }).find(|p| self.fits(p, None)) {
                        self.pieces.push(p);
                    }
                }
            }
        }
    }

    /// The first spot in these rows and columns where `p` fits.
    fn free_spot(&self, mut p: Placed, rows: std::ops::Range<i32>, cols: std::ops::Range<i32>) -> Option<Placed> {
        for y in rows {
            for x in cols.clone() {
                p.x = x;
                p.y = y;
                if self.fits(&p, None) {
                    return Some(p);
                }
            }
        }
        None
    }

    /// The hull plate's paint as the base piece's shape, row by row.
    pub fn base_spans(&self) -> Vec<(i32, i32, i32)> {
        base_spans(self.chassis())
    }

    /// The parts of `d` that need a body and have none on this hull.
    pub fn unplaced(&self, d: &Design) -> Vec<u32> {
        d.parts.iter().filter(|p| p.kind.needs_body() && !self.pieces.iter().any(|q| q.part == Some(p.id))).map(|p| p.id).collect()
    }

    /// The placed piece covering a plate cell, topmost first, bases last.
    pub fn piece_at(&self, x: i32, y: i32) -> Option<usize> {
        let hit = |i: &usize| self.pieces[*i].cells().iter().any(|&(cx, cy, _)| (cx, cy) == (x, y));
        let order: Vec<usize> = (0..self.pieces.len()).rev().collect();
        order.iter().copied().filter(|i| !self.pieces[*i].piece().base).find(hit).or_else(|| order.iter().copied().find(hit))
    }

    /// The paint as one colour (or none) per cell.
    pub fn paint_grid(&self) -> Vec<Option<Colour>> {
        let mut g = vec![None; (PLATE_W * PLATE_H) as usize];
        for p in &self.paint {
            for y in p.y0.max(0)..=p.y1.min(PLATE_H - 1) {
                for x in p.x0.max(0)..=p.x1.min(PLATE_W - 1) {
                    g[(y * PLATE_W + x) as usize] = Some(p.colour);
                }
            }
        }
        g
    }

    /// Sets the paint from one colour per cell, as few rectangles as a
    /// greedy pass finds (rows first, then grown down).
    pub fn set_paint_grid(&mut self, g: &[Option<Colour>]) {
        let mut done = vec![false; g.len()];
        let mut out = Vec::new();
        let at = |x: i32, y: i32| (y * PLATE_W + x) as usize;
        for y in 0..PLATE_H {
            for x in 0..PLATE_W {
                let Some(c) = g[at(x, y)] else { continue };
                if done[at(x, y)] {
                    continue;
                }
                let mut x1 = x;
                while x1 + 1 < PLATE_W && g[at(x1 + 1, y)] == Some(c) && !done[at(x1 + 1, y)] {
                    x1 += 1;
                }
                let mut y1 = y;
                while y1 + 1 < PLATE_H && (x..=x1).all(|xx| g[at(xx, y1 + 1)] == Some(c) && !done[at(xx, y1 + 1)]) {
                    y1 += 1;
                }
                for yy in y..=y1 {
                    for xx in x..=x1 {
                        done[at(xx, yy)] = true;
                    }
                }
                out.push(Paint { colour: c, x0: x, y0: y, x1, y1 });
            }
        }
        self.paint = out;
    }

    /// Paints one cell (None scrapes it bare).
    pub fn paint_cell(&mut self, x: i32, y: i32, c: Option<Colour>) {
        if !(0..PLATE_W).contains(&x) || !(0..PLATE_H).contains(&y) {
            return;
        }
        let mut g = self.paint_grid();
        g[(y * PLATE_W + x) as usize] = c;
        self.set_paint_grid(&g);
    }

    /// Paints the cells joined to (x, y) that have the same paint as it,
    /// stopping at the hull's and treads' edges.
    pub fn fill(&mut self, x: i32, y: i32, c: Option<Colour>) {
        if !(0..PLATE_W).contains(&x) || !(0..PLATE_H).contains(&y) {
            return;
        }
        let mut g = self.paint_grid();
        let from = g[(y * PLATE_W + x) as usize];
        if from == c {
            return;
        }
        // the edges of the hull and treads hold the fill in, whatever is
        // drawn over them
        let walls: std::collections::HashSet<(i32, i32)> = self
            .pieces
            .iter()
            .filter(|p| p.piece().base || p.piece().body_of.contains(&Kind::TrackLeft))
            .flat_map(|p| p.cells())
            .filter(|&(_, _, ch)| "─│╭╮╰╯╓╖╙╜║╟╢═╔╗╚╝".contains(ch))
            .map(|(x, y, _)| (x, y))
            .collect();
        let wall = |x: i32, y: i32| walls.contains(&(x, y));
        let start_wall = wall(x, y);
        let mut stack = vec![(x, y)];
        while let Some((x, y)) = stack.pop() {
            let i = (y * PLATE_W + x) as usize;
            if g[i] != from || (wall(x, y) != start_wall) {
                continue;
            }
            g[i] = c;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if (0..PLATE_W).contains(&nx) && (0..PLATE_H).contains(&ny) {
                    stack.push((nx, ny));
                }
            }
        }
        self.set_paint_grid(&g);
    }
}

/// The piece that is the body of a part of this kind and mount.
pub fn piece_for(kind: Kind, mount: Mount) -> Option<&'static str> {
    Some(match kind {
        Kind::Bumper if mount == Mount::All => "bumper-ring",
        Kind::Bumper => "bumper",
        Kind::Whisker => "whisker",
        Kind::Ranger => "eye",
        Kind::PelletGun => "gun",
        Kind::Lobber => "lobber",
        Kind::Radar => "radar",
        Kind::Compass => "compass",
        Kind::Gauge => "gauge",
        Kind::Sounder => "sounder",
        Kind::Gyro => "gyro",
        Kind::TrackLeft | Kind::TrackRight => "tread",
        _ => return None,
    })
}

/// The side of the rover a placed piece is on: which edge of the hull its
/// middle is nearest, the hull being a bit longer than it is wide.
pub fn side_of(p: &Placed) -> Mount {
    let (w, h) = p.size();
    let (cx, cy) = (p.x as f64 + w as f64 / 2.0, p.y as f64 + h as f64 / 2.0);
    let dx = (cx - MID_X) / 11.5;
    let dy = (cy - MID_Y) / 7.5;
    if dy.abs() >= dx.abs() {
        if dy < 0.0 { Mount::Nose } else { Mount::Tail }
    } else if dx < 0.0 {
        Mount::Left
    } else {
        Mount::Right
    }
}

/// Where a chassis's head and tail lights go: (piece, row, left x, right
/// x), on the first row at the front at least ten cells wide and the row
/// above the back edge.
fn light_spots(c: &Chassis) -> Vec<(&'static str, i32, i32, i32)> {
    let spans = base_spans(c);
    let at = |(y, a, b): (i32, i32, i32)| if b - a >= 20 { (y, a + 5, b - 7) } else { (y, a + 1, b - 3) };
    let mut out = Vec::new();
    if let Some(&front) = spans.iter().find(|s| s.2 - s.1 >= 10) {
        let (y, l, r) = at(front);
        out.push(("headlight", y, l, r));
    }
    if spans.len() >= 2 {
        let (y, l, r) = at(spans[spans.len() - 2]);
        out.push(("taillight", y, l, r));
    }
    out
}

/// The base piece's rectangle on the plate, edges included.
pub fn base_rect(c: &Chassis) -> (i32, i32, i32, i32) {
    let p = Placed { key: c.base, x: c.at.0, y: c.at.1, face: Face::N, mirror: false, part: None };
    let (w, h) = p.size();
    (c.at.0, c.at.1, c.at.0 + w - 1, c.at.1 + h - 1)
}

/// The base piece's shape, row by row: (row, first column, last column).
pub fn base_spans(c: &Chassis) -> Vec<(i32, i32, i32)> {
    let p = Placed { key: c.base, x: c.at.0, y: c.at.1, face: Face::N, mirror: false, part: None };
    p.stamp()
        .iter()
        .enumerate()
        .filter_map(|(dy, row)| {
            let first = row.chars().position(|ch| ch != '.')?;
            let last = row.chars().count() - 1 - row.chars().rev().position(|ch| ch != '.')?;
            Some((c.at.1 + dy as i32, c.at.0 + first as i32, c.at.0 + last as i32))
        })
        .collect()
}

/// Where the automatic look tries to put a piece, best first, worked out
/// from the hull's edges and the tracks (for the Mule, the spots it has
/// always used).
fn spots(key: &str, face: Face, c: &Chassis) -> Vec<(i32, i32)> {
    let (x0, y0, x1, y1) = base_rect(c);
    let (lt, rt) = (c.tracks[0], c.tracks[1]);
    let mid_y = (y0 + y1) / 2;
    match (key, face) {
        ("gun", _) => vec![(15, (y0 - 6).max(0))],
        ("bumper", Face::N) => vec![(8, y0 - 1), (8, lt.1 - 1)],
        ("bumper", Face::S) => vec![(8, y1 + 1)],
        ("bumper", Face::W) => vec![(lt.0 - 1, lt.1)],
        ("bumper", Face::E) => vec![(rt.0 + 5, rt.1)],
        ("bumper-ring", _) => vec![(2, lt.1 - 1)],
        ("whisker", Face::N) => vec![(x0 + 3, y0 - 2), (x1 - 3, y0 - 2), (x0 + 3, y0 - 3), (x1 - 3, y0 - 3), (x0 + 6, y0 - 2), (x1 - 6, y0 - 2), (x0 + 6, y0 - 3), (x1 - 6, y0 - 3)],
        ("whisker", Face::S) => vec![(x0 + 3, y1 + 1), (x1 - 3, y1 + 1), (x0 + 3, y1 + 2), (x1 - 3, y1 + 2), (x0 + 6, y1 + 1), (x1 - 6, y1 + 1), (x0 + 6, y1 + 2), (x1 - 6, y1 + 2)],
        ("whisker", Face::W) => vec![(lt.0 - 3, y0 + 3), (lt.0 - 3, y1 - 5), (lt.0 - 3, mid_y - 1)],
        ("whisker", Face::E) => vec![(rt.0 + 5, y0 + 3), (rt.0 + 5, y1 - 5), (rt.0 + 5, mid_y - 1)],
        ("eye", Face::N) => vec![(x0 + 2, y0 + 1), (x1 - 4, y0 + 1), (x0 + 5, y0 + 1), (x1 - 7, y0 + 1)],
        ("eye", Face::S) => vec![(x0 + 2, y1 - 1), (x1 - 4, y1 - 1), (x0 + 5, y1 - 1), (x1 - 7, y1 - 1)],
        ("eye", Face::W) => vec![(x0 + 1, y0 + 2), (x0 + 1, y1 - 6), (x0 + 1, mid_y - 2)],
        ("eye", Face::E) => vec![(x1 - 1, y0 + 2), (x1 - 1, y1 - 6), (x1 - 1, mid_y - 2)],
        ("lobber", _) => vec![(17, y1 - 4)],
        ("radar", _) => vec![(x0 + 2, y1 - 5), (x1 - 6, y1 - 5)],
        ("compass", _) => vec![(x1 - 5, y1 - 5), (x0 + 3, y1 - 5)],
        ("gauge", _) => vec![(x0 + 3, y0 + 4), (x1 - 5, y0 + 4)],
        ("sounder", _) => vec![(x0 + 7, y1 - 4), (x1 - 9, y1 - 4), (x0 + 7, y0 + 5), (x1 - 9, y0 + 5), (x0 + 3, y1 - 3), (x1 - 5, y1 - 3)],
        ("gyro", _) => vec![(x1 - 5, y0 + 5), (x0 + 3, y0 + 5)],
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
            if let Some((r, g, b)) = c.ink.map(Ink::rgb).or(c.mark.map(Colour::ink)) {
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
/// cell, lines and glyphs in the rover's own meters (x right, y forward).
/// The feet count `Sketch::tracks` gives a hover skirt: no feet, no
/// wheels, a ripple round its edge instead.
pub const HOVER: u8 = u8::MAX;

#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    pub paint: Vec<Option<(u8, u8, u8)>>,
    pub lines: Vec<SketchLine>,
    /// Key pieces: where, the glyph, its ink, and the part it is the body of.
    pub glyphs: Vec<(f64, f64, char, Ink, Option<u32>)>,
    /// Each track's rectangle in the rover's meters (left, front, right,
    /// back), whether it drives on the left, and how many feet it walks on
    /// (0 for treads, wheels, pods and skis, which roll; `HOVER` for a
    /// hover skirt, which floats).
    pub tracks: Vec<([f64; 4], bool, u8)>,
    /// How far from the middle anything reaches, in meters.
    pub reach: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchLine {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub ink: Ink,
    /// A gun barrel: drawn as a glyph at the angles glyphs have.
    pub barrel: bool,
    /// The part it is the body of, to light while it works.
    pub part: Option<u32>,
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
        let mut tracks = Vec::new();
        for pl in &h.pieces {
            let pc = pl.piece();
            let (w, ht) = pl.size();
            let (x0, y0, x1, y1) = (pl.x as f64, pl.y as f64, (pl.x + w) as f64, (pl.y + ht) as f64);
            let line = |a: (f64, f64), b: (f64, f64), barrel: bool| SketchLine { from: to_local(a.0, a.1), to: to_local(b.0, b.1), ink: pc.ink, barrel, part: pl.part };
            if pc.body_of.contains(&Kind::TrackLeft) {
                let (l, t) = to_local(x0 + 0.5, y0 + 0.5);
                let (r, b) = to_local(x1 - 0.5, y1 - 0.5);
                let feet = match pl.key {
                    "legs" => 2,
                    "spider" => 4,
                    "hover" => HOVER,
                    _ => 0,
                };
                tracks.push(([l, t, r, b], (x0 + x1) / 2.0 < MID_X, feet));
            }
            if pc.arena == Arena::Panel {
                let (r, g, b) = pc.ink.rgb();
                for (x, y, _) in pl.cells() {
                    if (0..PLATE_W).contains(&x) && (0..PLATE_H).contains(&y) {
                        paint[(y * PLATE_W + x) as usize] = Some((r / 2, g / 2, b / 2));
                    }
                }
            }
            if pc.base {
                // the base's own shape, row by row, through its edge glyphs
                let c = CHASSIS_KINDS.iter().find(|c| c.base == pl.key).unwrap_or(&CHASSIS_KINDS[0]);
                let spans = base_spans(&Chassis { at: (pl.x, pl.y), ..*c });
                let mid = |x: i32, y: i32| (x as f64 + 0.5, y as f64 + 0.5);
                if let (Some(first), Some(last)) = (spans.first(), spans.last()) {
                    lines.push(line(mid(first.1, first.0), mid(first.2, first.0), false));
                    lines.push(line(mid(last.1, last.0), mid(last.2, last.0), false));
                }
                for w in spans.windows(2) {
                    let ((ya, aa, ba), (yb, ab, bb)) = (w[0], w[1]);
                    lines.push(line(mid(aa, ya), mid(ab, yb), false));
                    lines.push(line(mid(ba, ya), mid(bb, yb), false));
                }
                continue;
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
                    glyphs.push((lx, ly, c, pc.ink, pl.part));
                }
                Arena::Barrel(c) => {
                    let stamp = pl.stamp();
                    let at = stamp.iter().enumerate().find_map(|(dy, r)| r.chars().position(|ch| ch == '●').map(|dx| (dx as f64 + 0.5, dy as f64 + 0.5)));
                    if let Some((dx, dy)) = at {
                        lines.push(line((x0 + dx, y0), (x0 + dx, y0 + dy - 1.0), true));
                        let (lx, ly) = to_local(x0 + dx, y0 + dy);
                        glyphs.push((lx, ly, c, pc.ink, pl.part));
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
        Sketch { paint, lines, glyphs, tracks, reach: reach + 0.05 }
    }

    /// The paint at a point in the rover's own meters.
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

/// A box glyph's arms: up, right, down, left; 0 none, 1 light, 2 heavy,
/// 3 double.
fn arms(c: char) -> Option<[u8; 4]> {
    const D: u8 = 3;
    const H: u8 = 2;
    Some(match c {
        '─' => [0, 1, 0, 1],
        '│' => [1, 0, 1, 0],
        '┌' | '╭' => [0, 1, 1, 0],
        '┐' | '╮' => [0, 0, 1, 1],
        '└' | '╰' => [1, 1, 0, 0],
        '┘' | '╯' => [1, 0, 0, 1],
        '├' => [1, 1, 1, 0],
        '┤' => [1, 0, 1, 1],
        '┬' => [0, 1, 1, 1],
        '┴' => [1, 1, 0, 1],
        '┼' => [1, 1, 1, 1],
        '╴' => [0, 0, 0, 1],
        '╵' => [1, 0, 0, 0],
        '╶' => [0, 1, 0, 0],
        '╷' => [0, 0, 1, 0],
        '━' => [0, H, 0, H],
        '┃' => [H, 0, H, 0],
        '┏' => [0, H, H, 0],
        '┓' => [0, 0, H, H],
        '┗' => [H, H, 0, 0],
        '┛' => [H, 0, 0, H],
        '┣' => [H, H, H, 0],
        '┫' => [H, 0, H, H],
        '┳' => [0, H, H, H],
        '┻' => [H, H, 0, H],
        '╋' => [H, H, H, H],
        '═' => [0, D, 0, D],
        '║' => [D, 0, D, 0],
        '╔' => [0, D, D, 0],
        '╗' => [0, 0, D, D],
        '╚' => [D, D, 0, 0],
        '╝' => [D, 0, 0, D],
        '╠' => [D, D, D, 0],
        '╣' => [D, 0, D, D],
        '╦' => [0, D, D, D],
        '╩' => [D, D, 0, D],
        '╬' => [D, D, D, D],
        '╓' => [0, 1, D, 0],
        '╖' => [0, 0, D, 1],
        '╙' => [D, 1, 0, 0],
        '╜' => [D, 0, 0, 1],
        '╟' => [D, 1, D, 0],
        '╢' => [D, 0, D, 1],
        '╨' => [D, 1, 0, 1],
        '╥' => [0, 1, D, 1],
        '╫' => [D, 1, D, 1],
        '╒' => [0, D, 1, 0],
        '╕' => [0, 0, 1, D],
        '╘' => [1, D, 0, 0],
        '╛' => [1, 0, 0, D],
        '╞' => [1, D, 1, 0],
        '╡' => [1, 0, 1, D],
        '╤' => [0, D, 1, D],
        '╧' => [1, D, 0, D],
        '╪' => [1, D, 1, D],
        _ => return None,
    })
}

/// Which quarters of a cell a block glyph fills: top left, top right,
/// bottom left, bottom right.
fn quarters(c: char) -> Option<[bool; 4]> {
    Some(match c {
        '▘' => [true, false, false, false],
        '▝' => [false, true, false, false],
        '▖' => [false, false, true, false],
        '▗' => [false, false, false, true],
        '▀' => [true, true, false, false],
        '▄' => [false, false, true, true],
        '▌' => [true, false, true, false],
        '▐' => [false, true, false, true],
        '▚' => [true, false, false, true],
        '▞' => [false, true, true, false],
        '▙' => [true, false, true, true],
        '▛' => [true, true, true, false],
        '▜' => [true, true, false, true],
        '▟' => [false, true, true, true],
        '█' => [true, true, true, true],
        _ => return None,
    })
}

/// One plate cell drawn twice as big, as the four glyphs of a 2x2 block:
/// top left, top right, bottom left, bottom right. Lines run on into
/// the next cell, blocks and Braille scale exactly, round things become
/// rings and dots, and anything else sits in the top left.
pub fn magnify(c: char) -> [char; 4] {
    if let Some([_, r, d, _]) = arms(c) {
        let h = [' ', '─', '━', '═'][r as usize];
        let v = [' ', '│', '┃', '║'][d as usize];
        return [c, h, v, ' '];
    }
    // a tread's texture stays fine rather than growing into a chequer
    if matches!(c, '▚' | '▞') {
        return [c; 4];
    }
    if let Some(q) = quarters(c) {
        return q.map(|on| if on { '█' } else { ' ' });
    }
    if ('\u{2800}'..='\u{28FF}').contains(&c) {
        // a dot at (col, row) of the 2x4 grid; each becomes 2x2 dots
        let bits = c as u32 - 0x2800;
        let dot = |col: u32, row: u32| -> bool {
            let bit = match (col, row) {
                (0, 3) => 6,
                (1, 3) => 7,
                (0, r) => r,
                (_, r) => r + 3,
            };
            bits & (1 << bit) != 0
        };
        let cell = |i: u32, j: u32| -> char {
            let mut out = 0u32;
            for lr in 0..4 {
                if dot(i, 2 * j + lr / 2) {
                    for lc in 0..2 {
                        let bit = match (lc, lr) {
                            (0, 3) => 6,
                            (1, 3) => 7,
                            (0, r) => r,
                            (_, r) => r + 3,
                        };
                        out |= 1 << bit;
                    }
                }
            }
            char::from_u32(0x2800 + out).unwrap_or(' ')
        };
        return [cell(0, 0), cell(1, 0), cell(0, 1), cell(1, 1)];
    }
    match c {
        '▓' | '▒' | '░' | '≡' | '▣' => [c; 4],
        '╳' => ['╲', '╱', '╱', '╲'],
        '╲' => ['╲', ' ', ' ', '╲'],
        '╱' => [' ', '╱', '╱', ' '],
        '●' | '•' => ['▗', '▖', '▝', '▘'],
        '◉' | '◎' | 'o' | 'O' | '○' => ['╭', '╮', '╰', '╯'],
        '◘' => ['▛', '▜', '▙', '▟'],
        '(' => [' ', '╭', ' ', '╰'],
        ')' => ['╮', ' ', '╯', ' '],
        '◢' => [' ', '◢', '◢', '█'],
        '◣' => ['◣', ' ', '█', '◣'],
        '◤' => ['█', '◤', '◤', ' '],
        '◥' => ['◥', '█', ' ', '◥'],
        '▮' => ['▐', '▌', '▐', '▌'],
        '↑' => ['╱', '╲', '▕', '▏'],
        '↓' => ['▕', '▏', '╲', '╱'],
        _ => [c, ' ', ' ', ' '],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{self, Design};

    fn builtins() -> Vec<Design> {
        [design::STARTER, design::TUMBLER, design::SPROCKET, design::KETTLE, design::NIGHTJAR, design::SLEET, design::COMET, design::BLIXT, design::WALRUS, design::ECHO, design::MARMANDE]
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
    fn lua_and_bot_rovers_keep_their_hulls() {
        let mut d = Design::from_lua(crate::lua::STARTER, "Scribbler");
        assert!(d.hull.is_none());
        let mut h = Hull::auto(&Design::blank("x"));
        h.pieces.push(Placed { key: "beacon", x: 18, y: 12, face: Face::N, mirror: false, part: None });
        d.hull = Some(h.clone());
        let text = d.lua_text().unwrap();
        assert!(text.contains(design::LUA_HULL));
        let back = Design::from_lua(&text, "x");
        assert_eq!(back.hull, Some(h.clone()));
        assert_eq!(back.lua, d.lua, "the script itself is unchanged");
        assert_eq!(Design::from_lua(&back.lua_text().unwrap(), "x").lua_text(), back.lua_text(), "saving twice adds nothing");
        let mut b = Design::from_bot("icewire bot 1\nname Dodger\nrun python3 dodger.py\n", "x", None).unwrap();
        b.hull = Some(h.clone());
        let back = Design::from_bot(&b.bot_text().unwrap(), "x", None).unwrap();
        assert_eq!(back.hull, Some(h));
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
    fn paint_survives_the_grid() {
        let mut h = Hull::auto(&Design::blank("Paint"));
        let g = h.paint_grid();
        let before = h.paint.clone();
        h.set_paint_grid(&g);
        assert_eq!(h.paint_grid(), g);
        assert!(h.paint.len() <= before.len() + 1, "greedy rectangles stay few: {:?}", h.paint);
        h.paint_cell(20, 10, Some(Colour::Red));
        assert_eq!(h.paint_grid()[(10 * PLATE_W + 20) as usize], Some(Colour::Red));
        h.paint_cell(20, 10, None);
        assert_eq!(h.paint_grid()[(10 * PLATE_W + 20) as usize], None);
    }

    #[test]
    fn fill_stays_inside_the_hull() {
        let mut h = Hull::auto(&Design::blank("Fill"));
        h.paint.clear();
        h.fill(19, 12, Some(Colour::Amber));
        let g = h.paint_grid();
        assert_eq!(g[(12 * PLATE_W + 19) as usize], Some(Colour::Amber));
        // outside the hull's edge stays bare
        assert_eq!(g[(2 * PLATE_W + 19) as usize], None);
        assert_eq!(g[(12 * PLATE_W + 1) as usize], None);
    }

    #[test]
    fn sides_follow_where_a_piece_sits() {
        let p = |x, y| Placed { key: "eye", x, y, face: Face::N, mirror: false, part: None };
        assert_eq!(side_of(&p(18, 7)), Mount::Nose);
        assert_eq!(side_of(&p(18, 19)), Mount::Tail);
        assert_eq!(side_of(&p(9, 12)), Mount::Left);
        assert_eq!(side_of(&p(28, 12)), Mount::Right);
    }

    #[test]
    fn schemes_paint_the_whole_plate() {
        for (n, name) in SCHEMES.iter().enumerate() {
            let mut h = Hull::auto(&Design::blank("x"));
            h.scheme(n, Colour::Blue, Colour::Amber);
            let g = h.paint_grid();
            let inside: Vec<Option<Colour>> = (6..=20).flat_map(|y| (8..=30).map(move |x| (x, y))).map(|(x, y)| g[(y * PLATE_W + x) as usize]).collect();
            assert!(inside.iter().all(|c| c.is_some()), "{name}");
            assert_eq!(inside.contains(&Some(Colour::Amber)), n != 0, "{name}");
            if let Ok(dir) = std::env::var("ICEWIRE_SNAP") {
                std::fs::write(format!("{dir}/scheme-{n}.ansi"), ansi(&h)).unwrap();
            }
        }
    }

    #[test]
    fn show_the_builtins() {
        // cargo test show_the_builtins -- --nocapture
        for d in builtins() {
            println!("{}\n{}", d.name, plate_text(&Hull::auto(&d)));
        }
    }

    #[test]
    fn magnified_glyphs_join_up() {
        assert_eq!(magnify('─'), ['─', '─', ' ', ' ']);
        assert_eq!(magnify('╭'), ['╭', '─', '│', ' ']);
        assert_eq!(magnify('║'), ['║', ' ', '║', ' ']);
        assert_eq!(magnify('╟'), ['╟', '─', '║', ' ']);
        assert_eq!(magnify('▀'), ['█', '█', ' ', ' ']);
        assert_eq!(magnify('▚'), ['▚'; 4]);
        assert_eq!(magnify('▙'), ['█', ' ', '█', '█']);
        assert_eq!(magnify('⣿'), ['⣿'; 4]);
        assert_eq!(magnify('⠁'), ['⠛', '⠀', '⠀', '⠀']);
        assert_eq!(magnify('⢀'), ['⠀', '⠀', '⠀', '⣤']);
        assert_eq!(magnify('Q'), ['Q', ' ', ' ', ' ']);
        // every glyph in the library magnifies to something
        for p in LIBRARY {
            for st in p.stamps {
                for row in *st {
                    for c in row.chars() {
                        assert!(magnify(c).iter().all(|g| !g.is_control()));
                    }
                }
            }
        }
    }
}
