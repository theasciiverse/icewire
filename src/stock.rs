//! The station's stores: what every hull piece costs, which crate from
//! Earth brought it, and a line on what it does. Each challenge has a
//! budget (`Challenge::budget`), and a rover over it does not run.
//!
//! Crates come on the supply run, one after each league night won, so
//! the stores fill as the season goes on. Progress is the league's own
//! (`campaign::load`); nothing else is saved.

use crate::hull::{self, Hull};

pub struct Stock {
    pub key: &'static str,
    /// Credits.
    pub cost: u32,
    /// The crate that brought it: 0 was on the station from the start,
    /// crate n comes after night n is won.
    pub crate_no: usize,
    /// What it does, in a line.
    pub blurb: &'static str,
}

pub struct Crate {
    pub title: &'static str,
    /// A line for the result card when it comes in.
    pub note: &'static str,
}

/// The crates, in the order they come; the first is what the station
/// already had.
pub const CRATES: [Crate; 7] = [
    Crate { title: "The station's stores", note: "" },
    Crate { title: "Spares from Houston", note: "Oskar signs for a crate off the supply shuttle: spares from a robotics lab in Houston, packed in shredded newspaper." },
    Crate { title: "The Kiruna crate", note: "A crate from the mining school in Kiruna comes in, with a note in Swedish nobody can read, a narrow little hull and tracked pods for snow." },
    Crate { title: "Surplus from Bangalore", note: "Ruben's friend at the Bangalore yard has sent surplus: a cupola, armour plate and a rooftop beacon, all scuffed." },
    Crate { title: "The Rotterdam pallet", note: "A whole pallet from a Rotterdam dock firm arrives, bolted to a hull so wide it barely fits the lift, with a pair of hover skirts off a harbour ferry tied on top." },
    Crate { title: "The Osaka box", note: "A long box from a walking-machine lab in Osaka: two kinds of legs, and a pennant somebody tucked in for the winner." },
    Crate { title: "The Tromsø parcel", note: "A flat parcel from the polar institute in Tromsø: wheels with steel studs in them, and a card that says only, for when you go outside." },
];

pub static STOCK: &[Stock] = &[
    // the chassis, by their base pieces
    Stock { key: "hull", cost: 100, crate_no: 0, blurb: "The Mule: the station's work rover, room for most things." },
    Stock { key: "hull-skiff", cost: 120, crate_no: 2, blurb: "The Skiff: narrow and light, quick to turn, small to hit, short of room." },
    Stock { key: "hull-hauler", cost: 150, crate_no: 4, blurb: "The Hauler: wide and heavy, hard to shove, carries heavy kit best, easy to hit." },
    // tracks
    Stock { key: "tread", cost: 40, crate_no: 0, blurb: "Grips best and turns on the spot; the heaviest." },
    Stock { key: "wheels", cost: 30, crate_no: 1, blurb: "Lighter and quicker off the line; slide in hard corners." },
    Stock { key: "studs", cost: 45, crate_no: 6, blurb: "Wheels with steel studs: the best thing on glaze that is not floating; they bog in snow." },
    Stock { key: "skis", cost: 35, crate_no: 2, blurb: "The lightest and fastest flat out; wide, slow turns and little grip." },
    Stock { key: "pods", cost: 50, crate_no: 2, blurb: "Two short tracked pods a side: nearly a tread's grip, a little quicker." },
    Stock { key: "legs", cost: 60, crate_no: 5, blurb: "Two legs a side: they never slide and step round sharply, but they walk, not roll." },
    Stock { key: "spider", cost: 80, crate_no: 5, blurb: "Four legs a side: slow, but nothing grips the ice like them or turns on the spot faster." },
    Stock { key: "hover", cost: 70, crate_no: 4, blurb: "A hover skirt a side: fastest of all flat out, but it hardly grips and drifts on round corners." },
    // weapons
    Stock { key: "gun", cost: 60, crate_no: 0, blurb: "A turret for the pellet gun, barrel to the front." },
    Stock { key: "cupola", cost: 60, crate_no: 3, blurb: "A rounder housing for the pellet gun; shoots the same." },
    Stock { key: "lobber", cost: 80, crate_no: 0, blurb: "Lobs slush over walls; heavy." },
    // sensors
    Stock { key: "eye", cost: 15, crate_no: 0, blurb: "A ranger's eye: sees where it faces." },
    Stock { key: "lens", cost: 15, crate_no: 1, blurb: "A ranger's lens: the same eye in a square frame." },
    Stock { key: "whisker", cost: 10, crate_no: 0, blurb: "Feels a wall before the hull does." },
    Stock { key: "bumper", cost: 20, crate_no: 0, blurb: "A bar along one side that knows when it is hit." },
    Stock { key: "bumper-ring", cost: 45, crate_no: 0, blurb: "A bumper all the way round; heavy." },
    Stock { key: "radar", cost: 50, crate_no: 0, blurb: "Finds the other rover." },
    Stock { key: "mast", cost: 50, crate_no: 2, blurb: "Finds the other rover, on a mast instead of a dish." },
    Stock { key: "compass", cost: 25, crate_no: 0, blurb: "Points to the beacon." },
    Stock { key: "gauge", cost: 15, crate_no: 0, blurb: "Reads the rover's charge." },
    Stock { key: "sounder", cost: 20, crate_no: 0, blurb: "Hears what the ground ahead is: snow, glaze or rough ice." },
    Stock { key: "gyro", cost: 40, crate_no: 0, blurb: "Turns the rover without the tracks." },
    // armour and weight
    Stock { key: "armour", cost: 40, crate_no: 3, blurb: "Takes a quarter off every hit on the side it covers (two on a side, more); heavy." },
    Stock { key: "ballast", cost: 10, crate_no: 1, blurb: "Dead weight: harder to shove off the ice, slower off the line." },
    // decoration: the rover drives the same
    Stock { key: "taillight", cost: 5, crate_no: 0, blurb: "Decoration: a red light at the back." },
    Stock { key: "headlight", cost: 5, crate_no: 0, blurb: "Decoration: a lamp at the front." },
    Stock { key: "hatch", cost: 5, crate_no: 0, blurb: "Decoration: a hatch on the deck." },
    Stock { key: "vent", cost: 5, crate_no: 0, blurb: "Decoration: a cooling vent." },
    Stock { key: "grille", cost: 5, crate_no: 1, blurb: "Decoration: a radiator grille." },
    Stock { key: "fin", cost: 10, crate_no: 1, blurb: "Decoration: a tail fin." },
    Stock { key: "spotlight", cost: 10, crate_no: 2, blurb: "Decoration: a small spotlight." },
    Stock { key: "aerial", cost: 5, crate_no: 2, blurb: "Decoration: a whip aerial." },
    Stock { key: "beacon", cost: 15, crate_no: 3, blurb: "Decoration: an orange rooftop beacon." },
    Stock { key: "spoiler", cost: 15, crate_no: 4, blurb: "Decoration: a tail spoiler, for looking fast." },
    Stock { key: "flag", cost: 5, crate_no: 5, blurb: "Decoration: a pennant on a pole." },
];

pub fn stock(key: &str) -> Option<&'static Stock> {
    STOCK.iter().find(|s| s.key == key)
}

pub fn cost(key: &str) -> u32 {
    stock(key).map(|s| s.cost).unwrap_or(0)
}

/// Whether the piece is in the stores after this many nights won.
pub fn arrived(key: &str, won: usize) -> bool {
    stock(key).is_none_or(|s| s.crate_no <= won)
}

/// What a hull costs: every piece on it, the base plate included.
pub fn hull_cost(h: &Hull) -> u32 {
    h.pieces.iter().map(|p| cost(p.key)).sum()
}

/// The pieces a crate brings.
pub fn in_crate(n: usize) -> Vec<&'static hull::Piece> {
    hull::LIBRARY.iter().filter(|p| stock(p.key).is_some_and(|s| s.crate_no == n)).collect()
}

/// The shelves of the stores, in order, and which pieces sit on each.
pub fn shelf(p: &hull::Piece) -> &'static str {
    use crate::parts::Kind;
    if p.base {
        return "Chassis";
    }
    match p.body_of.first() {
        Some(Kind::TrackLeft | Kind::TrackRight) => "Running gear",
        Some(Kind::PelletGun | Kind::Lobber) => "Weapons",
        Some(_) => "Sensors",
        None if matches!(p.key, "armour" | "ballast") => "Armour and weight",
        None => "Decoration",
    }
}

pub const SHELVES: [&str; 6] = ["Chassis", "Running gear", "Weapons", "Sensors", "Armour and weight", "Decoration"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_is_in_stock() {
        for p in hull::LIBRARY {
            let s = stock(p.key).unwrap_or_else(|| panic!("{} has no price", p.key));
            assert!(s.crate_no < CRATES.len(), "{}", p.key);
            assert!(s.cost > 0, "{}", p.key);
            assert!(!s.blurb.is_empty() && !s.blurb.contains(['\u{2014}', '\u{2013}']));
        }
        for s in STOCK {
            assert!(hull::piece(s.key).is_some(), "{} is not a piece", s.key);
        }
        // every chassis has a price, and the Mule is on the station
        for c in &hull::CHASSIS_KINDS {
            assert!(stock(c.base).is_some(), "{}", c.name);
        }
        assert!(arrived("hull", 0));
        // every part has a body on the station from the start, so any
        // wiring can run on the first night
        for k in crate::parts::ALL {
            if !k.needs_body() {
                continue;
            }
            for m in k.mounts().iter().copied().chain([crate::parts::Mount::Nose]) {
                if let Some(key) = hull::piece_for(k, m) {
                    assert!(arrived(key, 0), "{key} for {k:?} is not on the station at the start");
                }
            }
        }
        for n in 1..CRATES.len() {
            assert!(!in_crate(n).is_empty(), "crate {n} is empty");
        }
    }
}

#[cfg(test)]
mod measure {
    #[test]
    #[ignore]
    fn costs_table() {
        use crate::design::*;
        for (n, src) in [("starter", STARTER), ("tumbler", TUMBLER), ("sprocket", SPROCKET), ("kettle", KETTLE), ("nightjar", NIGHTJAR), ("sleet", SLEET), ("comet", COMET), ("blixt", BLIXT), ("walrus", WALRUS), ("echo", ECHO), ("marmande", MARMANDE)] {
            let d = Design::from_text(src).unwrap();
            let h = d.look();
            let keys: Vec<_> = h.pieces.iter().map(|p| format!("{}={}", p.key, super::cost(p.key))).collect();
            println!("{n:10} {:4} {}", super::hull_cost(&h), keys.join(" "));
        }
    }
}

#[cfg(test)]
mod budget_tests {
    use crate::challenge;
    use crate::design::*;

    /// Every rover the game gives you or sets against you fits the
    /// challenges it is meant for.
    #[test]
    fn built_in_rovers_fit_their_budgets() {
        let fits = |src: &str, ch: &str| {
            let h = Design::from_text(src).unwrap().look();
            let b = challenge::ALL[challenge::by_id(ch).unwrap()].budget;
            assert!(super::hull_cost(&h) <= b, "{} costs {} over {ch}'s {b}", Design::from_text(src).unwrap().name, super::hull_cost(&h));
        };
        for c in &challenge::ALL {
            fits(STARTER, c.id);
            if let Some(o) = c.opponent {
                fits(o, c.id);
            }
        }
        for ch in ["boiler-room", "laundry", "dome"] {
            fits(SLEET, ch);
        }
    }
}
