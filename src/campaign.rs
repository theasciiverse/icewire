//! The league: a first season in the halls of Conamara Station, seven
//! nights, and a second out on the ice, six; each night a scene, a
//! challenge and what came after. Progress is one number in
//! `$XDG_STATE_HOME/icewire/league.txt`: how many nights are won.

use crate::store::state_dir;

pub struct Chapter {
    pub title: &'static str,
    pub challenge: &'static str,
    pub before: &'static str,
    pub after: &'static str,
}

/// Where each season starts, and what it is called.
pub const SEASONS: [(usize, &str); 2] = [(0, "Season one: the halls"), (7, "Season two: out on the ice")];

pub const CHAPTERS: [Chapter; 13] = [
    Chapter {
        title: "First Night",
        challenge: "ring-hall",
        before: "Your first week on Conamara Station, and you still can't sleep through the hum of the heaters. At two in the morning you follow a strange whirring down to Ring Hall and find a dozen people in dressing gowns standing round a work rover.

A woman with a paper notebook looks you up and down. \"Ines,\" she says. \"Night league. You're the new glaciologist? Good. You know about ice.\"

She pushes a rover into your hands. Somebody has painted HOMER on its side. \"One lap, eight checkpoints. Hana has the stopwatch. Don't hit the laundry.\"",
        after: "Hana clicks the stopwatch and shows it to Ines, who writes something in the notebook without a word. Then she turns the page round to face you: your name, in pencil, at the bottom of a long list.

\"Tomorrow night,\" she says. \"Oskar has been boasting again.\"",
    },
    Chapter {
        title: "Seed Stock",
        challenge: "cold-stores",
        before: "Oskar runs the stores and talks the way the heaters hum: all the time, and mostly to himself. \"Under three minutes,\" he tells you, for the fourth time, leading you into the cold.

Rows of seed racks vanish into the frost, every aisle the same. \"The hatch is at the far end. Your compass will tell you exactly where it is. That's the trap.\" He grins. \"Keep one side to the racks, the old hands say. I never listen to the old hands.\"",
        after: "The hatch clanks open and your rover rolls out into the loading bay, frosted white. Oskar checks his watch, then checks it again.

\"Mine was faster,\" he says. Nobody believes him, and he doesn't seem to mind at all.",
    },
    Chapter {
        title: "Meltwater",
        challenge: "puck",
        before: "Sami from the pump room has scraped a circle on the floor and is pouring a bucket of warm water over it. \"The Puck,\" Sami says, as the water turns to glass. \"Two rovers in. One rover out.\"

Tumbler sits on the far side, dented and proud. \"Tumbler has never been pushed out by a newcomer. Eighty-five percent on the tracks, every time. Nobody needs more.\"

Behind you, somebody laughs.",
        after: "Tumbler spins slowly on the slick ice beyond the line, and Sami picks it up like a cat that has fallen off a shelf. \"Fine,\" Sami says. \"Fine. Next time I'm trying ninety.\"

Ines writes in the notebook. \"Next time,\" she says, \"there's the boiler room.\"",
    },
    Chapter {
        title: "Sparks",
        challenge: "boiler-room",
        before: "Down in the boiler room the pipes knock and steam, and the league watches from the gantry. Ruben from comms is fitting a pellet gun to his rover, Sprocket. \"It's for clearing frost off the dish,\" he says, not very convincingly.

He talks about home while he works: his daughter's school play, the snow there, the forty minutes every message takes to cross the dark. \"Out here you need something to think about at night. This is mine.\"

Ines hands you a pellet gun and a lobber. \"Every rover starts with a hundred charge. Run out and you stall.\"",
        after: "Sprocket stalls by a boiler, its lights going dim. Ruben laughs and gathers it up.

\"She'd have loved that,\" he says, meaning his daughter, and goes off to record a message telling her all about it. Forty minutes there. Forty minutes back.",
    },
    Chapter {
        title: "The Long Window",
        challenge: "long-window",
        before: "Hana takes you up to the observation corridor on the upper deck, where a sign says NO RUNNING and Jupiter fills half the window, its great storm turning slowly.

\"My second course,\" she says. \"The whole length of the window, down past the old airlock, round the stores lift and home. Fastest lap on Europa.\" She looks out at the planet for a long moment. \"I grew tomatoes once, in a garden, with sky over it. Go on, then.\"",
        after: "Hana stops the watch and reads it twice. \"Hm,\" she says, which from Hana is a medal.

On the way back she shows you the tomatoes in hydroponics, red under the grow lamps, and gives you one to take to bed.",
    },
    Chapter {
        title: "Laundry Night",
        challenge: "laundry",
        before: "Thursday is laundry night, and under the drum of the dryers the whole league turns out. Ines rolls Kettle out from behind the folding table. It is the plainest rover you have seen: no paint, no name on the side, one dent.

\"Kettle doesn't hurry,\" Ines says. \"It keeps its distance, it faces you, and it keeps firing. It lobs when you're far. Most rovers beat themselves against it.\" She opens the notebook. \"Somebody once beat it by going round the machines.\"",
        after: "Kettle stalls between two washers. Ines looks at it for a long time, then at you, then writes a single line in the notebook and closes it.

\"There's one more match,\" she says quietly. \"In the dome, at midnight. Nobody says who wires the other rover.\"",
    },
    Chapter {
        title: "Lights Out",
        challenge: "dome",
        before: "At midnight the lights in the dome go out, and there is nothing overhead but Jupiter and the stars. The league sits round the edge in the dark.

On the far side waits Nightjar: matte black, no markings, wired by somebody nobody will name. It lobs from range, it presses in when you are weak, and it backs off when it is.

\"Whoever wins,\" Ines says, \"keeps the notebook for a year.\"",
        after: "Nightjar stalls under the stars. Somebody turns the lights up, and a tall woman in a station director's jacket steps out of the dark to pick it up. Director Okafor. The league goes very quiet.

\"Twelve years,\" she says, \"I've been waiting for somebody to beat it.\" She takes the notebook from Ines and writes your name at the top of a fresh page. \"Same time tomorrow.\"

Out in the window, Jupiter rises over the ice.",
    },
    Chapter {
        title: "Snow Day",
        challenge: "landing-field",
        before: "You have had the notebook for nine days when Director Okafor stops at your table and puts down a key.

\"Crawler two,\" she says. \"It seats fourteen and it has a heater. I do not want to know why anybody would need it at two in the morning.\" She takes one of your chips. \"The halls are getting small for you people.\"

So the league goes outside, fourteen in the crawler with their noses to the glass. The vents have been snowing for a week. In the middle of the landing field stands a shuttle, white to the knees, and everybody looks at it a little too long before they look at the course.",
        after: "Your rover comes round the last drift with its lights full of frost, and the crawler shakes with stamping feet.

Hana reads you the time. Then she nods at the shuttle. \"That's mine, you know. When the window opens. Eleven years, and they've finally found somebody who can grow a tomato.\"

Nobody says anything. Ines turns up the heater.",
    },
    Chapter {
        title: "The Mirror",
        challenge: "mirror",
        before: "\"You have never seen my rover,\" says Oskar, \"because it is too fast to see.\" Then he opens the crate, and there it is after all: Blixt, yellow, very clean, with a white stripe down the middle.

The lake is as flat as a table. Jupiter lies in it upside down, storm and all, so that the two rovers seem to be parked in the sky.

\"No stopwatch tonight,\" Hana says. \"Both at once. First one home.\" Oskar has gone quiet, which nobody has ever heard before.",
        after: "Blixt goes past the last checkpoint sideways, and then past it again, backwards, and comes to rest a long way out with its lights still on.

\"It was faster,\" says Ines, writing.

\"It was,\" Oskar says happily. \"Did you see it? It was so much faster.\" He walks out over the stars to fetch it.",
    },
    Chapter {
        title: "The Ridge",
        challenge: "ridge",
        before: "For three days no messages have come from home. Ruben has slept in the comms room, and looks it. \"It's the relay on the ridge,\" he says. \"The ice moved and took the mast down. The box is still out there, still blinking. A person in a suit can't get through. It's all rubble and corners.\"

He looks round the crawler, at fourteen people who build small stubborn machines for no reason at all.

\"I'm not asking the league,\" he says. \"I'm just saying it aloud in front of it.\"",
        after: "The rover comes back out of the ridge with one light broken and the relay box on its back, blinking.

By morning the messages are coming in, three days of them all at once, and there is a line outside the comms room down to the laundry. Ruben's is a drawing of a rover. It has eyelashes. He pins it over the console and goes to bed.",
    },
    Chapter {
        title: "The Plug",
        challenge: "plug",
        before: "\"I tried ninety,\" Sami says. \"Ninety was not the answer. The answer was a bigger rover.\"

Walrus takes two people to lift out of the crawler. It is as wide as a door. Sami has found a vent that blew itself out and froze over, a perfect round plug of glaze with a cap of snow in the middle, and has walked its edge with a pot of red paint.

Beyond the paint the ice slopes away into the dark. \"I have a rope on mine,\" Sami says. \"You might like a rope on yours.\"",
        after: "Walrus goes over the edge slowly, with great dignity, and the rope runs out, and holds.

\"A hundred percent,\" says Sami, hauling, \"and the widest hull there is.\" A pause, and some more hauling. \"I'm not saying anything about next time.\"

Hana laughs until she has to sit down. Then she stops. There is one supply window left before hers.",
    },
    Chapter {
        title: "The Dish Farm",
        challenge: "dish-farm",
        before: "The dishes stand in rows with their faces to a small blue star. Ruben walks you down between them and pats each pylon as he passes.

\"My daughter wants to know if I won,\" he says. \"I told her about you. She said, then build a better one, papa.\" He sets Echo down in the snow. There is a pair of eyelashes painted on its nose. \"So this one is by both of us. She did the wiring diagram. I only changed the parts that would have set fire to it.\"",
        after: "Echo's lights go out one by one, the eyelashes last.

Ruben is already composing the message. \"I'll tell her it was close,\" he says. \"Was it close?\"

You tell him it was close.

\"She'll have a new diagram by Thursday,\" he says, and looks up at the small blue star as if it might already be on its way.",
    },
    Chapter {
        title: "The Long Way Home",
        challenge: "long-way-home",
        before: "The window opens at six. At two the whole league is in the crawler, and Hana comes in last with a box under her arm.

\"I never said I didn't have one,\" she says.

Marmande is red, and round, and beautifully made, and there is eleven years of polish on it. Hana hands Ines the stopwatch, and Ines holds it as if it were an egg.

\"From the relay hut to the front door,\" says Hana. \"Over everything. The long way.\" She looks at you, and there is nothing kind in it at all. \"Don't you dare let me win.\"",
        after: "The two rovers stand ticking in the airlock, snow melting off them into one puddle.

\"Good,\" says Hana. \"Good. Now I can go.\" She takes the stopwatch back from Ines, looks at it, and hangs it round your neck. Marmande she leaves on the shelf in hydroponics, among the tomatoes, with its lights on.

At six the shuttle goes up without a sound. The league stands at the long window in dressing gowns until it is one more star, and then a little longer.

Ines opens the notebook to a fresh page and holds out the pencil. \"Well?\" she says. \"Same time tomorrow?\"",
    },
];

/// How many nights are won; the next one is open.
pub fn load() -> usize {
    state_dir().and_then(|d| std::fs::read_to_string(d.join("league.txt")).ok()).and_then(|t| t.trim().strip_prefix("won ").and_then(|n| n.trim().parse().ok())).unwrap_or(0).min(CHAPTERS.len())
}

pub fn save(won: usize) {
    if let Some(d) = state_dir() {
        let _ = std::fs::write(d.join("league.txt"), format!("won {won}\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_chapter_has_its_challenge() {
        for c in &CHAPTERS {
            assert!(crate::challenge::by_id(c.challenge).is_some(), "{}", c.challenge);
            let outside = crate::challenge::ALL[crate::challenge::by_id(c.challenge).unwrap()].outside;
            let night = CHAPTERS.iter().position(|d| d.challenge == c.challenge).unwrap();
            assert_eq!(outside, night >= SEASONS[1].0, "{}: the second season is the one outside", c.challenge);
            assert!(c.title.chars().count() <= 17 && !(c.before.to_string() + c.after).contains(['\u{2014}', '\u{2013}']));
        }
        assert_eq!(load(), 0, "no state folder in tests");
    }
}
