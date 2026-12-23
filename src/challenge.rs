//! The challenges of the night league at Conamara Station: races, a
//! maze, a shoving match and battles; then the second season's, out on
//! the ice, where the ground changes underfoot.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    /// Every checkpoint in order.
    Race,
    /// Reach the exit hatch.
    Maze,
    /// Push the other rover out of the ring.
    Sumo,
    /// Stall the other rover before it stalls you.
    Battle,
}

#[derive(Clone)]
pub struct Challenge {
    pub id: &'static str,
    pub name: &'static str,
    /// Who runs it and what it is, in a line.
    pub tagline: &'static str,
    pub brief: &'static str,
    pub goal: Goal,
    pub map: &'static str,
    /// Seconds before the clock runs out.
    pub limit: f64,
    /// Seconds to beat for two and three stars; in a battle, the charge
    /// to have left instead.
    pub par: [f64; 2],
    /// Starting headings in degrees, player then opponent.
    pub headings: [f64; 2],
    /// The ring's radius in meters, for the Puck.
    pub ring: Option<f64>,
    /// The other rover, as rover-file text.
    pub opponent: Option<&'static str>,
    /// What the compass beacon is here.
    pub beacon: &'static str,
    /// Credits a rover's hull may cost here (`stock`).
    pub budget: u32,
    /// Out on the surface, walled by ice ridges instead of the station.
    pub outside: bool,
}

pub const ALL: [Challenge; 13] = [
    Challenge {
        id: "ring-hall",
        name: "Ring Hall Run",
        tagline: "One lap of the lower deck, eight checkpoints",
        brief: "Ring Hall runs right round Conamara Station's lower deck, \
past the laundry, the pump columns and the long window where Jupiter \
hangs over the ice. After the night shift it is empty, and Hana from \
hydroponics keeps the stopwatch. Eight checkpoints, in order, one lap. \
The compass bearing always points at the next one.",
        goal: Goal::Race,
        map: include_str!("../challenges/ring-hall.txt"),
        limit: 120.0,
        par: [50.0, 39.0],
        headings: [90.0, 0.0],
        ring: None,
        opponent: None,
        beacon: "the next checkpoint",
        budget: 350,
        outside: false,
    },
    Challenge {
        id: "cold-stores",
        name: "The Cold Stores",
        tagline: "Aisles of seed racks and one hatch out",
        brief: "Racks of frozen seed stock, aisles that all look alike, \
frost on every rail. Somewhere at the far corner is the hatch to the \
loading bay. Your compass knows exactly where it is. It knows nothing \
about the shelves in between. Oskar swears his rover found it in under \
three minutes, and the old hands only say: keep one side to the racks \
and never let go.",
        goal: Goal::Maze,
        map: include_str!("../challenges/cold-stores.txt"),
        limit: 300.0,
        par: [210.0, 175.0],
        headings: [90.0, 0.0],
        ring: None,
        opponent: None,
        beacon: "the hatch",
        budget: 350,
        outside: false,
    },
    Challenge {
        id: "puck",
        name: "The Puck",
        tagline: "A ring on the pump room floor, and Tumbler",
        brief: "A circle scraped into the pump room floor and a bucket of \
meltwater to make it slick. In the other corner waits Tumbler, Sami's \
rover, which has never been pushed out by a newcomer. Sami runs its \
tracks at eighty-five percent and says nobody needs more. Push it over the \
edge of the ring. Stay inside yourself. The compass points at Tumbler, \
and whiskers and rangers see the edge.",
        goal: Goal::Sumo,
        map: include_str!("../challenges/puck.txt"),
        limit: 60.0,
        par: [35.0, 21.0],
        headings: [90.0, 270.0],
        ring: Some(5.0),
        opponent: Some(crate::design::TUMBLER),
        beacon: "Tumbler",
        budget: 400,
        outside: false,
    },
    Challenge {
        id: "boiler-room",
        name: "Sparks in the Boiler Room",
        tagline: "First battle: Ruben's Sprocket among the pipes",
        brief: "The boiler room is warm, loud and full of pipes, which is \
why the league fights there: nobody upstairs hears a thing. Ruben from \
comms built Sprocket out of spare parts and a pellet gun meant for \
knocking frost off the antenna. Every rover starts with 100 charge. A \
pellet takes 5, a slush ball 15, and a rover at 0 stalls where it \
stands. Stall Sprocket before it stalls you. Radar finds it through the \
pipes; the compass points at it too.",
        goal: Goal::Battle,
        map: include_str!("../challenges/boiler-room.txt"),
        limit: 90.0,
        par: [50.0, 90.0],
        headings: [90.0, 270.0],
        ring: None,
        opponent: Some(crate::design::SPROCKET),
        beacon: "Sprocket",
        budget: 450,
        outside: false,
    },
    Challenge {
        id: "long-window",
        name: "The Long Window",
        tagline: "Six checkpoints under Jupiter, one hairpin",
        brief: "The observation corridor on the upper deck, where Jupiter \
fills half the sky and a sign says NO RUNNING. Hana's second course: \
the whole length of the window, down past the old airlock, a hairpin \
round the stores lift and home along the lower hall. Six checkpoints. \
Hana says it is the fastest lap on Europa if you dare.",
        goal: Goal::Race,
        map: include_str!("../challenges/long-window.txt"),
        limit: 120.0,
        par: [50.0, 37.5],
        headings: [90.0, 0.0],
        ring: None,
        opponent: None,
        beacon: "the next checkpoint",
        budget: 350,
        outside: false,
    },
    Challenge {
        id: "laundry",
        name: "Laundry Night",
        tagline: "Kettle, among the washers and the dryers",
        brief: "Thursday is laundry night, and the drum of the dryers \
covers anything. Ines, who runs the league and keeps its results in a \
paper notebook, fields Kettle: patient, steady, and never in a hurry to \
get close. It keeps its distance, turns to face you and keeps firing. \
Somebody once beat it by going round the machines.",
        goal: Goal::Battle,
        map: include_str!("../challenges/laundry.txt"),
        limit: 90.0,
        par: [30.0, 55.0],
        headings: [135.0, 315.0],
        ring: None,
        opponent: Some(crate::design::KETTLE),
        beacon: "Kettle",
        budget: 500,
        outside: false,
    },
    Challenge {
        id: "dome",
        name: "Lights Out in the Dome",
        tagline: "The last match, under the stars",
        brief: "The observation dome, after the lights go out at midnight, \
with nothing overhead but Jupiter and the stars. Waiting in the far \
side is Nightjar, a rover nobody has seen win or lose, wired by \
somebody nobody will name. It lobs from range, closes in when you are \
weak and backs off when it is. This is the match the whole league comes \
to watch.",
        goal: Goal::Battle,
        map: include_str!("../challenges/dome.txt"),
        limit: 120.0,
        par: [10.0, 20.0],
        headings: [90.0, 270.0],
        ring: None,
        opponent: Some(crate::design::NIGHTJAR),
        beacon: "Nightjar",
        budget: 550,
        outside: false,
    },
    Challenge {
        id: "landing-field",
        name: "The Landing Field",
        tagline: "A lap round a shuttle, in the snow",
        brief: "Outside, at last. The vents have been throwing up frost all \
week and it has settled on the landing field in drifts, knee-high to a \
rover. Six checkpoints round the shuttle. The straight line goes through \
the snow; the ground crew's swept lanes go round it. Hana has moved her \
stopwatch to the crawler's window. A sounder tells snow from ice before \
you are in it.",
        goal: Goal::Race,
        map: include_str!("../challenges/landing-field.txt"),
        limit: 120.0,
        par: [50.0, 40.0],
        headings: [90.0, 0.0],
        ring: None,
        opponent: None,
        beacon: "the next checkpoint",
        budget: 400,
        outside: true,
    },
    Challenge {
        id: "mirror",
        name: "The Mirror",
        tagline: "Against Blixt, on a frozen lake",
        brief: "A vent opened under the ice in the spring, flooded a hollow \
and froze again, smooth as glass: Jupiter lies in it upside down. Oskar \
has brought Blixt, the rover that was always faster, and this time it is \
on the same course at the same time as you. First one home wins. On the \
glaze a rover goes where it was going, whatever its tracks say.",
        goal: Goal::Race,
        map: include_str!("../challenges/mirror.txt"),
        limit: 120.0,
        par: [36.0, 30.5],
        headings: [90.0, 90.0],
        ring: None,
        opponent: Some(crate::design::BLIXT),
        beacon: "the next checkpoint",
        budget: 400,
        outside: true,
    },
    Challenge {
        id: "ridge",
        name: "The Ridge",
        tagline: "A maze of broken ice and rubble",
        brief: "Two plates of ice meet a kilometer from the station and grind \
each other to pieces, a few centimeters a year. What is left is a maze: \
walls of blue ice, and passages choked with rubble. The survey team lost \
a relay box on the far side. Your compass knows where. The rubble stops \
wheels and tears at skirts, and nobody has walked it but the ones with \
legs.",
        goal: Goal::Maze,
        map: include_str!("../challenges/ridge.txt"),
        limit: 300.0,
        par: [110.0, 92.0],
        headings: [90.0, 0.0],
        ring: None,
        opponent: None,
        beacon: "the relay box",
        budget: 400,
        outside: true,
    },
    Challenge {
        id: "plug",
        name: "The Plug",
        tagline: "A ring on a frozen vent, and Walrus",
        brief: "An old vent, plugged with its own meltwater: a disc of glaze \
ten meters across with a crust of snow in the middle. Sami has built \
Tumbler a big sibling. Walrus sits on the widest hull in the stores, \
runs at a hundred percent and does not care for small talk. Push it off \
the plug. On the snow you can get a grip; on the glaze, only what you \
brought with you.",
        goal: Goal::Sumo,
        map: include_str!("../challenges/plug.txt"),
        limit: 90.0,
        par: [40.0, 18.0],
        headings: [90.0, 270.0],
        ring: Some(5.0),
        opponent: Some(crate::design::WALRUS),
        beacon: "Walrus",
        budget: 450,
        outside: true,
    },
    Challenge {
        id: "dish-farm",
        name: "The Dish Farm",
        tagline: "Ruben's Echo, among the antennas",
        brief: "Forty dishes stand out here listening to Earth, on pylons \
sunk in the ice, with drifts and rubble banked up between them. Ruben \
knows every one by name. His new rover, Echo, carries both weapons on \
track pods, comes straight at you and never quite stops. Every rover \
starts with 100 charge; a pellet takes 5, a slush ball 15. Whoever picks \
the ground picks the fight.",
        goal: Goal::Battle,
        map: include_str!("../challenges/dish-farm.txt"),
        limit: 120.0,
        par: [15.0, 35.0],
        headings: [90.0, 270.0],
        ring: None,
        opponent: Some(crate::design::ECHO),
        beacon: "Echo",
        budget: 550,
        outside: true,
    },
    Challenge {
        id: "long-way-home",
        name: "The Long Way Home",
        tagline: "Against Hana's own rover",
        brief: "From the relay hut to the airlock door by the long way: over \
the drifts, across the end of the frozen lake, through the edge of the \
ridge and home. Hana has held the stopwatch for everybody else for eleven \
years. Tonight she has given it to Ines. Marmande is hers, red as a \
tomato, and it slows down for exactly as long as it must. First one home \
wins.",
        goal: Goal::Race,
        map: include_str!("../challenges/long-way-home.txt"),
        limit: 150.0,
        par: [44.0, 41.0],
        headings: [90.0, 90.0],
        ring: None,
        opponent: Some(crate::design::MARMANDE),
        beacon: "the next checkpoint",
        budget: 450,
        outside: true,
    },
];

pub fn by_id(id: &str) -> Option<usize> {
    ALL.iter().position(|c| c.id == id)
}

impl Challenge {
    /// Stars for a win: one for winning, more for beating par (a time,
    /// or in a battle the charge left).
    pub fn stars(&self, secs: f64, charge: f64) -> u8 {
        if self.goal == Goal::Battle {
            1 + (charge >= self.par[0]) as u8 + (charge >= self.par[1]) as u8
        } else {
            1 + (secs <= self.par[0]) as u8 + (secs <= self.par[1]) as u8
        }
    }

    /// What the second and third stars ask for, in words.
    pub fn par_text(&self) -> [String; 2] {
        if self.goal == Goal::Battle {
            [format!("with {} charge left", self.par[0]), format!("with {} charge left", self.par[1])]
        } else {
            [format!("under {} s", self.par[0]), format!("under {} s", self.par[1])]
        }
    }
}
