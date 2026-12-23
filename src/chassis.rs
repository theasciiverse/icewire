//! How a rover's build drives: mass, inertia, centre of mass, its two
//! tracks (kind and where they sit) and where its guns are, worked out
//! once per run from its hull.
//!
//! Every number is a factor against the reference build: the Mule's plate
//! with a tread either side where the automatic hull puts them and nothing
//! heavy on it. There every factor is exactly 1 and every offset exactly
//! 0, so such a rover drives bit for bit as rovers did before hulls.
//! Chips (compass, gauge, gyro), eyes, whiskers, logic and decoration
//! weigh nothing: the build bites through the heavy kit.

use crate::design::Design;
use crate::hull::{self, CELL_M, Hull, MID_X, MID_Y, ROW_M};
use crate::parts::Kind;

/// The Mule's frame, the reference: its mass and turning inertia. Other
/// chassis carry their own (hull::CHASSIS_KINDS).
const CHASSIS: f64 = 20.0;
const CHASSIS_INERTIA: f64 = 1.0;
/// How hard an off-centre mass pulls: radians a second of turn per meter
/// of offset at full power forwards.
const PULL: f64 = 7.5;
/// A shot's kick round, radians a second per meter the gun sits off centre.
const RECOIL: f64 = 3.0;
/// Half the distance between the treads where the automatic hull puts
/// them: tread middles at columns 5.5 and 33.5.
const HALF_SPAN: f64 = 14.0 * CELL_M;

/// How a kind of track drives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub name: &'static str,
    /// Push, against treads.
    pub thrust: f64,
    /// Drag along the rover, and across it (grip), against treads.
    pub drag_fwd: f64,
    pub drag_side: f64,
    /// How hard it turns the rover, against treads.
    pub turn: f64,
    /// How it stands on snow, glaze and rough ice, against itself on
    /// plain ice.
    pub off: [Footing; 3],
}

/// What the ground is, tile by tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ground {
    /// Swept ice, as in the station's halls: every factor is one.
    #[default]
    Ice,
    /// Drifts of plume frost: slow going for anything that sinks in.
    Snow,
    /// Meltwater frozen again, slick as glass: tracks slip and slide.
    Glaze,
    /// Broken ice, knee-high rubble: whatever rolls or floats is stopped
    /// by it, legs step over.
    Rough,
}

impl Ground {
    pub fn name(self) -> &'static str {
        match self {
            Ground::Ice => "ice",
            Ground::Snow => "snow",
            Ground::Glaze => "glaze",
            Ground::Rough => "rough",
        }
    }
}

/// How a track does on one kind of ground: its push, its drag along, its
/// grip across and its turn, as factors on what it does on plain ice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footing {
    pub push: f64,
    pub drag: f64,
    pub grip: f64,
    pub turn: f64,
}

const fn foot(push: f64, drag: f64, grip: f64, turn: f64) -> Footing {
    Footing { push, drag, grip, turn }
}

const PLAIN: Footing = foot(1.0, 1.0, 1.0, 1.0);

impl Track {
    pub fn footing(&self, g: Ground) -> Footing {
        match g {
            Ground::Ice => PLAIN,
            Ground::Snow => self.off[0],
            Ground::Glaze => self.off[1],
            Ground::Rough => self.off[2],
        }
    }
}

pub const TREADS: Track = Track { name: "treads", thrust: 1.0, drag_fwd: 1.0, drag_side: 1.0, turn: 1.0, off: [foot(0.8, 1.6, 1.2, 0.8), foot(0.6, 0.6, 0.3, 0.6), foot(0.85, 1.6, 1.0, 0.8)] };
pub const WHEELS: Track = Track { name: "wheels", thrust: 1.0, drag_fwd: 0.7, drag_side: 0.55, turn: 1.0, off: [foot(0.6, 2.4, 1.2, 0.7), foot(0.45, 0.6, 0.25, 0.4), foot(0.7, 2.4, 1.0, 0.7)] };
pub const SKIS: Track = Track { name: "skis", thrust: 0.75, drag_fwd: 0.4, drag_side: 0.35, turn: 0.7, off: [foot(1.0, 1.0, 1.5, 1.1), foot(0.35, 0.8, 0.35, 0.35), foot(0.5, 8.0, 2.0, 0.5)] };
/// Two short tracked pods a side: nearly a tread's grip, a little quicker.
pub const PODS: Track = Track { name: "track pods", thrust: 1.0, drag_fwd: 0.9, drag_side: 0.8, turn: 0.9, off: [foot(0.95, 1.2, 1.2, 0.95), foot(0.65, 0.65, 0.35, 0.6), foot(0.8, 1.9, 1.0, 0.75)] };
/// Two legs a side: they never slide, and step round sharply, but walk.
pub const LEGS: Track = Track { name: "walker legs", thrust: 1.05, drag_fwd: 1.3, drag_side: 1.6, turn: 1.15, off: [foot(0.85, 1.4, 1.1, 0.9), foot(0.75, 0.8, 0.5, 0.7), foot(1.0, 1.05, 1.0, 1.0)] };
/// Four legs a side: slow, gripping the ice like nothing else and
/// turning on the spot fastest of all.
pub const SPIDER: Track = Track { name: "spider legs", thrust: 1.25, drag_fwd: 1.8, drag_side: 2.2, turn: 1.5, off: [foot(0.9, 1.2, 1.1, 0.95), foot(0.85, 0.85, 0.6, 0.8), foot(1.0, 1.0, 1.0, 1.0)] };

/// A hover skirt a side, a fan blowing under it: the fastest thing on
/// the ice flat out, but it hardly grips, turns wide and drifts on.
pub const HOVER: Track = Track { name: "hover skirts", thrust: 0.7, drag_fwd: 0.4, drag_side: 0.15, turn: 0.55, off: [foot(1.0, 1.1, 1.0, 1.0), foot(1.0, 1.0, 1.0, 1.0), foot(0.6, 8.0, 4.0, 0.6)] };

/// Studded wheels: steel studs bite the ice, glaze above all, and hold
/// the wheel back everywhere else.
pub const STUDS: Track = Track { name: "studded wheels", thrust: 0.95, drag_fwd: 0.95, drag_side: 0.85, turn: 0.95, off: [foot(0.65, 2.2, 1.2, 0.75), foot(0.95, 0.95, 0.9, 0.95), foot(0.75, 2.2, 1.0, 0.75)] };

/// The track a piece is, if it is one.
pub fn track_of(key: &str) -> Option<Track> {
    match key {
        "tread" => Some(TREADS),
        "wheels" => Some(WHEELS),
        "studs" => Some(STUDS),
        "skis" => Some(SKIS),
        "pods" => Some(PODS),
        "legs" => Some(LEGS),
        "spider" => Some(SPIDER),
        "hover" => Some(HOVER),
        _ => None,
    }
}

/// What a piece weighs.
pub fn mass_of(key: &str) -> f64 {
    match key {
        "tread" => 2.0,
        "wheels" => 1.2,
        "studs" => 1.6,
        "skis" => 0.8,
        "pods" => 2.2,
        "legs" => 1.6,
        "spider" => 2.0,
        "hover" => 1.0,
        "gun" | "cupola" => 1.5,
        "lobber" => 2.0,
        "radar" | "mast" => 0.8,
        "bumper" => 0.8,
        "bumper-ring" => 2.0,
        "armour" => 2.5,
        "ballast" => 3.0,
        _ => 0.0,
    }
}

/// One track as fitted: its kind, and how its push turns the rover
/// (1 for a left track where the treads go, -1 for a right one; further
/// out turns harder against the same grip, nearer the middle less).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fitted {
    pub track: Track,
    pub lever: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Build {
    pub mass: f64,
    /// Acceleration and shoves against the reference build (its mass over
    /// this one's).
    pub light: f64,
    /// How quickly the turn answers, against the reference.
    pub nimble: f64,
    /// The centre of mass to the right of the middle, meters.
    pub com_x: f64,
    /// And ahead of the middle (shown on the plate; nothing drives by it).
    pub com_y: f64,
    pub left: Option<Fitted>,
    pub right: Option<Fitted>,
    /// How far the guns sit right of the middle, meters.
    pub gun_x: f64,
    pub lob_x: f64,
    /// The disc it collides as, meters (the chassis's).
    pub radius: f64,
    /// Its motors against the Mule's.
    pub motor: f64,
    /// Which chassis.
    pub chassis: &'static str,
    /// Armour plates on each side: nose, right, tail, left.
    pub armour: [u8; 4],
}

/// What a hit on a side with this many plates still takes off: a quarter
/// less for each plate.
pub fn armoured(amount: f64, plates: u8) -> f64 {
    if plates == 0 { amount } else { amount * 0.75f64.powi(plates as i32) }
}

/// The reference: what a rover with no hull at all drives like.
#[cfg(test)]
pub fn reference() -> Build {
    let tread = Fitted { track: TREADS, lever: 1.0 };
    Build { mass: CHASSIS + 2.0 * mass_of("tread"), light: 1.0, nimble: 1.0, com_x: 0.0, com_y: 0.0, left: Some(tread), right: Some(Fitted { lever: -1.0, ..tread }), gun_x: 0.0, lob_x: 0.0, radius: crate::sim::RADIUS, motor: 1.0, chassis: "Mule", armour: [0; 4] }
}

/// A piece's middle in the rover's own meters (x right, y forward).
fn middle(p: &hull::Placed) -> (f64, f64) {
    let (w, h) = p.size();
    ((p.x as f64 + w as f64 / 2.0 - MID_X) * CELL_M, (MID_Y - p.y as f64 - h as f64 / 2.0) * ROW_M)
}

impl Build {
    pub fn of(h: &Hull, d: &Design) -> Build {
        let reference_mass = CHASSIS + 2.0 * mass_of("tread");
        // summed the way a build's is below, so the reference comes to
        // exactly the same bits
        let tread_i = mass_of("tread") * (HALF_SPAN * HALF_SPAN + 0.0 * 0.0);
        let reference_inertia = CHASSIS_INERTIA + tread_i + tread_i;
        let c = h.chassis();
        let mut mass = c.mass;
        let mut inertia = c.inertia;
        let mut moment = 0.0;
        let mut moment_y = 0.0;
        let mut b = Build { mass: 0.0, light: 1.0, nimble: 1.0, com_x: 0.0, com_y: 0.0, left: None, right: None, gun_x: 0.0, lob_x: 0.0, radius: c.radius, motor: c.motor, chassis: c.name, armour: [0; 4] };
        // the tracks: by the part a tread is the body of, else (Lua and bot
        // rovers) by which side it is on
        let mut treads: Vec<(&hull::Placed, Track, f64)> = h.pieces.iter().filter_map(|p| track_of(p.key).map(|t| (p, t, middle(p).0))).collect();
        treads.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (p, track, x) in &treads {
            let kind = p.part.and_then(|id| d.part(id)).map(|q| q.kind);
            let is_left = match kind {
                Some(Kind::TrackLeft) => true,
                Some(Kind::TrackRight) => false,
                _ if d.parts.is_empty() => *x < 0.0,
                _ => continue,
            };
            // the lever: as at the reference, -x over the half span
            let fitted = Fitted { track: *track, lever: -x / HALF_SPAN };
            if is_left && b.left.is_none() {
                b.left = Some(fitted);
            } else if !is_left && b.right.is_none() {
                b.right = Some(fitted);
            }
        }
        for p in &h.pieces {
            let m = mass_of(p.key);
            if m == 0.0 {
                continue;
            }
            let (x, y) = middle(p);
            mass += m;
            moment += m * x;
            moment_y += m * y;
            inertia += m * (x * x + y * y);
            match p.key {
                "gun" | "cupola" => b.gun_x = x,
                "lobber" => b.lob_x = x,
                "armour" => {
                    let side = match hull::side_of(p) {
                        crate::parts::Mount::Nose | crate::parts::Mount::All => 0,
                        crate::parts::Mount::Right => 1,
                        crate::parts::Mount::Tail => 2,
                        crate::parts::Mount::Left => 3,
                    };
                    b.armour[side] = b.armour[side].saturating_add(1);
                }
                _ => {}
            }
        }
        b.mass = mass;
        b.light = reference_mass / mass;
        b.nimble = reference_inertia / inertia;
        b.com_x = moment / mass;
        b.com_y = moment_y / mass;
        // two treads at the reference spots weigh in at the reference
        // inertia; a hull made from the parts keeps the guns centred
        b
    }

    /// The push forwards on this ground, before the drive inputs.
    pub fn thrust(&self, left: f64, right: f64, g: Ground) -> f64 {
        let push = |v: f64, t: Fitted| v * t.track.thrust * t.track.footing(g).push;
        let l = self.left.map(|t| push(left, t)).unwrap_or(0.0);
        let r = self.right.map(|t| push(right, t)).unwrap_or(0.0);
        (l + r) * self.light * self.motor
    }

    /// The tracks' turn (before TURN_TRACKS): at the reference, left minus
    /// right. A track turns by its lever, and a wider pair turns slower
    /// for the same grip (the turn goes as one over the span).
    pub fn steer(&self, left: f64, right: f64, g: Ground) -> f64 {
        let span = match (self.left, self.right) {
            (Some(a), Some(b)) => ((a.lever - b.lever) / 2.0).abs().max(0.25),
            _ => 1.0,
        };
        let turn = |v: f64, t: Fitted| v * t.track.turn * t.track.footing(g).turn * t.lever;
        let l = self.left.map(|t| turn(left, t)).unwrap_or(0.0);
        let r = self.right.map(|t| turn(right, t)).unwrap_or(0.0);
        (l + r) / (span * span)
    }

    /// The pull towards the heavy side, radians a second, for this push.
    pub fn pull(&self, left: f64, right: f64) -> f64 {
        PULL * self.com_x * (left + right)
    }

    /// Drag along and across on this ground, against treads on plain ice:
    /// the tracks' mean.
    pub fn drag(&self, g: Ground) -> (f64, f64) {
        let of = |t: Fitted| {
            let f = t.track.footing(g);
            (t.track.drag_fwd * f.drag, t.track.drag_side * f.grip)
        };
        match (self.left.map(of), self.right.map(of)) {
            (Some(a), Some(b)) => ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0),
            (Some(a), None) | (None, Some(a)) => a,
            (None, None) => (1.0, 1.0),
        }
    }

    /// Flat out, both tracks forwards: top speed (m/s) and the time to
    /// reach 1 m/s from standing (s), with the sim's drag along.
    pub fn speed(&self, g: Ground) -> (f64, f64) {
        use crate::sim::{DRAG_FWD, THRUST};
        let acc = self.thrust(1.0, 1.0, g) * THRUST;
        let drag = DRAG_FWD * self.drag(g).0;
        let top = acc / drag;
        let t = if top > 1.0 { -(1.0 - 1.0 / top).ln() / drag } else { f64::INFINITY };
        (top, t)
    }

    /// Spinning on the spot on the tracks alone, degrees a second.
    pub fn spin(&self) -> f64 {
        (self.steer(1.0, -1.0, Ground::Ice) * crate::sim::TURN_TRACKS).abs().to_degrees()
    }

    /// The kick round when a gun fires from x meters right of the middle.
    pub fn recoil(x: f64) -> f64 {
        RECOIL * x
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design;

    #[test]
    fn a_plain_mule_is_the_reference() {
        for src in [design::STARTER, design::TUMBLER, design::COMET] {
            let d = Design::from_text(src).unwrap();
            let b = Build::of(&d.look(), &d);
            let r = reference();
            assert_eq!(b, r, "{}", d.name);
            // the factors are exactly one, so the sim's sums are unchanged
            assert_eq!(b.thrust(0.7, 0.3, Ground::Ice), 0.7 + 0.3);
            assert_eq!(b.steer(0.7, 0.3, Ground::Ice), 0.7 - 0.3);
            assert_eq!(b.drag(Ground::Ice), (1.0, 1.0));
            assert_eq!(b.pull(1.0, 1.0), 0.0);
        }
    }

    #[test]
    fn heavy_kit_weighs_and_stays_centred() {
        for src in [design::KETTLE, design::NIGHTJAR, design::SLEET] {
            let d = Design::from_text(src).unwrap();
            let b = Build::of(&d.look(), &d);
            assert!(b.light < 1.0, "{} carries a turret and a mortar", d.name);
            assert!(b.com_x.abs() < 1e-12, "{}: the automatic hull is balanced, {}", d.name, b.com_x);
            assert_eq!(b.gun_x, 0.0);
        }
    }

    #[test]
    fn a_lopsided_build_pulls_to_its_heavy_side() {
        let d = Design::from_text(design::KETTLE).unwrap();
        let mut h = d.look();
        let gun = h.pieces.iter_mut().find(|p| p.key == "gun").unwrap();
        gun.x += 6;
        let b = Build::of(&h, &d);
        assert!(b.com_x > 0.0 && b.gun_x > 0.0);
        assert!(b.pull(1.0, 1.0) > 0.0, "pulls right, the way the heading turns positive");
    }

    #[test]
    fn wheels_slide_and_skis_glide() {
        let d = Design::from_text(design::STARTER).unwrap();
        let mut h = d.look();
        for p in h.pieces.iter_mut().filter(|p| p.key == "tread") {
            p.key = "wheels";
        }
        let w = Build::of(&h, &d);
        assert!(w.drag(Ground::Ice).1 < 1.0 && w.light > 1.0, "wheels: less grip, lighter");
        for p in h.pieces.iter_mut().filter(|p| p.key == "wheels") {
            p.key = "skis";
        }
        let s = Build::of(&h, &d);
        assert!(s.drag(Ground::Ice).0 < w.drag(Ground::Ice).0, "skis glide further");
        assert!(s.steer(1.0, 0.0, Ground::Ice) < 1.0, "and turn wider");
    }

    #[test]
    fn swapped_tracks_steer_backwards() {
        let d = Design::from_text(design::STARTER).unwrap();
        let mut h = d.look();
        let xs: Vec<i32> = h.pieces.iter().filter(|p| p.key == "tread").map(|p| p.x).collect();
        for p in h.pieces.iter_mut().filter(|p| p.key == "tread") {
            p.x = if p.x == xs[0] { xs[1] } else { xs[0] };
        }
        let b = Build::of(&h, &d);
        assert!(b.steer(1.0, 0.0, Ground::Ice) < 0.0, "the left track now sits on the right");
    }
}

#[cfg(test)]
mod armour_tests {
    use super::*;
    use crate::design::{self, Design};

    #[test]
    fn armour_covers_its_side() {
        assert_eq!(armoured(15.0, 0), 15.0);
        assert!((armoured(15.0, 1) - 11.25).abs() < 1e-12);
        let d = Design::from_text(design::STARTER).unwrap();
        let mut h = d.look();
        h.pieces.push(hull::Placed { key: "armour", x: 16, y: 0, face: hull::Face::N, mirror: false, part: None });
        h.pieces.push(hull::Placed { key: "armour", x: 36, y: 11, face: hull::Face::E, mirror: false, part: None });
        let b = Build::of(&h, &d);
        assert_eq!(b.armour, [1, 1, 0, 0]);
        assert!(b.mass > Build::of(&d.look(), &d).mass + 4.9);
    }
}
