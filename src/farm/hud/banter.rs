//! What the farmer says to themselves, word for word and as often as in the page's `banter.js`.

/// The words for a time of day.
fn hour(phase: &str) -> &'static [&'static str] {
    match phase {
        "sunrise" => &[
            "Sun's up. I'm up. Allegedly.",
            "Morning. Coffee first, farm second, pants maybe.",
        ],
        "noon" => &["Hot. Shade is my best friend and I love him."],
        "afternoon" => &["Perfect light for doing absolutely nothing."],
        "sunset" => &[
            "Golden hour. Nobody talk to me.",
            "That sky should be illegal. Ten out of ten.",
        ],
        "evening" => &["Lanterns soon. Cozy hours. My favourite hours."],
        "night" => &[
            "Night shift of one. Employee of the month, also one.",
            "Stars are out. So am I. Barely.",
        ],
        "midnight" => &["Bed. Eventually. Maybe one more thought. Gone."],
        _ => &[],
    }
}
const BLOCKED: &[&str] = &[
    "Wall. Undefeated. Respect.",
    "I could walk there. I'm choosing not to. Big difference.",
    "Who put a fence in my fence-free life?",
    "Walked into it on purpose. Part of the process.",
];
const BROKE: &[&str] = &[
    "My wallet's a very sad leaf right now.",
    "Coins: zero. Vibes: unlimited. Landlord: unconvinced.",
    "Financial plan: grow more stuff. Genius, honestly.",
];
const TASTING: &[&str] = &[
    "{}. Oh yeah. Oh, YEAH. Okay, calm down, me.",
    "{}. Tastes like a good decision. Rare for me.",
    "{}. Hold on, what was I doing? Doesn't matter. This.",
    "{}. Chef's kiss. Farmer's cough.",
    "{}. My lungs: \"Sir.\" Me: \"Shh.\"",
];
const HARVEST: &[&str] = &[
    "Look at you, all grown up. I'm not crying, you're crying.",
    "Heavy. Like my eyelids.",
    "Farming's just waiting with extra steps and sunburn.",
    "I did that. Well, the plant did. I supervised. Vigorously.",
];
const PLANTED: &[&str] = &[
    "Sleep tight, little guy. Don't tell the others where I put you.",
    "Grow big. No pressure. Some pressure.",
    "Another future snack. Or smoke. Or both.",
];
const WATERED: &[&str] = &["Hydrate or die-drate.", "Drink up, buddy. Not that fast!"];
const LOST: &[&str] = &[
    "He had a family. Probably. A big one.",
    "Catch and release. Mostly release. Aggressively release.",
    "Fish 1, me 0. I let him win. For his confidence.",
    "Somewhere a fish is telling this story and he's two feet longer.",
];
const CAUGHT: &[&str] = &[
    "Oh hello, handsome. Come here often?",
    "Dinner just walked in. Swam in. Flopped in.",
    "Reeled it in without spilling my chill. Look at me.",
    "Is it a big one? It feels like a big one. Don't check.",
];
const FISHING: &[&str] = &[
    "Fishing is just napping with a purpose.",
    "Come on, fishy. I've got snacks. Not for you.",
    "Patience is the whole game. Also snacks.",
];
const BOAT: &[&str] = &[
    "Captain of the good ship Chill.",
    "Wind in my hair, plan in my... nothing. Love it.",
    "Anchors aweigh, or whatever the line is.",
    "If I fall off, tell my plants I love them.",
];
const MOORED: &[&str] = &["Parked. Nailed it. Mostly. Okay, a little bit of the dock."];
const LEVEL: &[&str] = &[
    "Level up! I feel exactly the same. Great.",
    "Look at me, getting good at stuff. Who let that happen.",
];
const IDLE: &[&str] = &[
    "Wonder what the seedlings talk about. Me, probably.",
    "I should drink water. Or something. Probably.",
    "Why is lunch always the best idea?",
    "I had a great thought a minute ago. It left. No forwarding address.",
    "Somebody's gotta hold the horizon up. I volunteer. Sitting down.",
    "Do fish get thirsty? ...Sorry. Forget it.",
    "I'm not procrastinating. I'm marinating.",
];
const DIM: &[&str] = &[
    "Can't see my own hands. Three lamps, minimum.",
    "Very moody in here. Too moody. Where'd I put a lamp?",
    "Is it dark, or are my eyes closed? ...Dark. Needs lamps.",
];
const HIGH: &[&str] = &[
    "Colours are extra today.",
    "The grass is definitely waving at me. Hi, grass.",
    "Is it me or is the sea breathing?",
    "Wait. Are chickens just small dinosaurs? Huh. HUH.",
    "If I'm high on the farm, am I a high farmer? ...Ha. Ha ha.",
    "My hands are so big. No wait, small. Big. Whatever.",
    "I could explain it, but it wouldn't help.",
    "That tree is judging me. Quietly. Supportively.",
];
const SONGS: &[&[&str]] = &[
    &[
        "Water the rows and the rows water me…",
        "Tide's coming in and I'm not going anywhere…",
        "Hey, hey, little seedling, grow, grow, grow…",
    ],
    &[
        "One more hit and one more hill…",
        "Dock lights low, the kettle's on still…",
        "La la la, don't mind me, I'm busy being free…",
    ],
    &[
        "I caught a fish who caught my eye…",
        "He said 'let go' and so, goodbye…",
        "Nobody's listening. Perfect.",
    ],
    &[
        "Row, row, row my boat, gently down the… what was it…",
        "…the thing. The wet thing. Yes.",
        "Merrily, merrily, merrily. Nailed it.",
    ],
];

/// What may set them off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cue<'a> {
    /// What the farm just said.
    Said(&'a str),
    Caught,
    High,
    Hour(&'static str),
    /// Hardly a lamp in the house, after dark.
    Dim,
    /// Every few seconds: how high they are from 0 to 1, and how long nobody touched a key.
    Passing(f32, f32),
}

#[derive(Default)]
pub(super) struct Banter {
    quiet: f32,
    sang: Option<f32>,
    /// What is left of a song, and when each line of it comes.
    song: Vec<(f32, &'static str)>,
    /// Never the same joke twice until the pool has run dry.
    told: Vec<&'static str>,
    dice: u32,
}

const LINE: f32 = 3.2;

impl Banter {
    pub(super) fn new(dice: u32) -> Self {
        Self {
            dice: dice | 1,
            ..Self::default()
        }
    }

    fn roll(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice >> 8) as f32 / (1u32 << 24) as f32
    }

    fn pick(&mut self, from: &'static [&'static str]) -> &'static str {
        let fresh = |told: &[&str]| -> Vec<&'static str> {
            let all = from.iter().copied();
            all.filter(|line| !told.contains(line)).collect()
        };
        let mut left = fresh(&self.told);
        if left.is_empty() {
            self.told.retain(|line| !from.contains(line));
            left = fresh(&self.told);
        }
        let line = left[(self.roll() * left.len() as f32) as usize % left.len()];
        self.told.push(line);
        line
    }

    /// One of them this often, and then nothing for `hold` seconds.
    fn chance(
        &mut self,
        now: f32,
        often: f32,
        from: &'static [&'static str],
        hold: f32,
    ) -> Option<String> {
        if self.roll() >= often || now < self.quiet {
            return None;
        }
        self.quiet = now + hold;
        Some(self.pick(from).into())
    }

    /// The next line of a song, when it is time for it.
    pub(super) fn sings(&mut self, now: f32) -> Option<String> {
        let (at, line) = *self.song.first()?;
        (now >= at).then(|| {
            self.song.remove(0);
            format!("~ {line}")
        })
    }

    pub(super) fn hears(&mut self, now: f32, cue: Cue) -> Option<String> {
        match cue {
            Cue::Said(text) => self.answers(now, text),
            Cue::Caught => self.chance(now, 0.5, CAUGHT, 30.0),
            Cue::High => self.chance(now, 0.8, HIGH, 30.0),
            Cue::Hour(phase) => match hour(phase) {
                [] => None,
                lines => self.chance(now, 0.4, lines, 30.0),
            },
            Cue::Dim => self.at_once(now, DIM),
            Cue::Passing(..) if now < self.quiet => None,
            Cue::Passing(high, _)
                if high > 0.2
                    && self.sang.is_none_or(|at| now - at > 120.0)
                    && self.roll() < 0.4 =>
            {
                let song = SONGS[(self.roll() * SONGS.len() as f32) as usize % SONGS.len()];
                self.sang = Some(now);
                self.quiet = now + song.len() as f32 * LINE + 4.0;
                let lines = song.iter().enumerate();
                self.song = lines
                    .map(|(i, line)| (now + i as f32 * LINE, *line))
                    .collect();
                None
            }
            Cue::Passing(high, still) => {
                let dazed = (high > 0.2)
                    .then(|| self.chance(now, 0.25, HIGH, 30.0))
                    .flatten();
                if dazed.is_some() || still <= 40.0 {
                    return dazed;
                }
                self.chance(now, 0.35, IDLE, 60.0)
            }
        }
    }

    fn at_once(&mut self, now: f32, from: &'static [&'static str]) -> Option<String> {
        self.quiet = now + 30.0;
        Some(self.pick(from).into())
    }

    fn answers(&mut self, now: f32, text: &str) -> Option<String> {
        let low = text.to_lowercase();
        let any = |words: &[&str]| words.iter().any(|word| low.contains(word));
        // "Blue Dream: ..." is how a strain went down.
        if let Some((strain, rest)) = text.split_once(": ")
            && strain.chars().count() > 1
            && strain.starts_with(char::is_uppercase)
            && strain
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || " '_".contains(c))
            && rest.len() > 1
            && rest.ends_with('.')
        {
            self.quiet = now + 20.0;
            return Some(self.pick(TASTING).replace("{}", strain));
        }
        if any(&["can't walk", "clear a way", "does not fit"]) {
            self.chance(now, 0.2, BLOCKED, 30.0)
        } else if any(&["enough coins"]) {
            self.chance(now, 0.35, BROKE, 30.0)
        } else if any(&["got away", "snapped", "too soon"]) {
            self.chance(now, 0.5, LOST, 30.0)
        } else if any(&["premium harvest", "bumper crop", "harvest added"]) {
            self.chance(now, 0.3, HARVEST, 30.0)
        } else if any(&["boat moored"]) {
            self.chance(now, 0.4, MOORED, 30.0)
        } else if any(&["boat", "sail", "anchor", "board"]) {
            self.chance(now, 0.15, BOAT, 30.0)
        } else if any(&["reeled", "cast", "bite", "nibble"]) {
            self.chance(now, 0.1, FISHING, 30.0)
        } else if low.contains("level ") && low.contains(" reached") {
            self.at_once(now, LEVEL)
        } else if text == "Planted" {
            self.chance(now, 0.06, PLANTED, 30.0)
        } else if text == "Watered" {
            self.chance(now, 0.04, WATERED, 30.0)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_one_the_page_has() {
        let page = include_str!("../../../assets/farm/ui/banter.js");
        let hours = [
            "sunrise",
            "noon",
            "afternoon",
            "sunset",
            "evening",
            "night",
            "midnight",
        ];
        let all = [
            BLOCKED, BROKE, TASTING, HARVEST, PLANTED, WATERED, LOST, CAUGHT, FISHING, BOAT,
            MOORED, LEVEL, IDLE, DIM, HIGH,
        ];
        let songs = SONGS.iter().copied();
        let lines = all
            .into_iter()
            .chain(songs)
            .chain(hours.map(hour))
            .flatten();
        let mut count = 0;
        for line in lines {
            assert!(page.contains(&line.replace("{}", "${s}")), "{line}");
            count += 1;
        }
        assert_eq!(count, 79);
    }

    #[test]
    fn a_strain_is_always_tasted_by_name_and_then_it_is_quiet() {
        let mut banter = Banter::new(7);
        let said = banter.hears(0.0, Cue::Said("Blue Dream: light and easy."));
        assert!(said.unwrap().contains("Blue Dream"));
        for _ in 0..200 {
            assert_eq!(banter.hears(5.0, Cue::Caught), None);
        }
    }

    #[test]
    fn a_song_comes_a_line_at_a_time_and_no_joke_twice() {
        let mut banter = Banter::new(3);
        let mut now = 0.0;
        while banter.song.is_empty() {
            now += 60.0;
            banter.hears(now, Cue::Passing(0.9, 0.0));
        }
        assert!(banter.sings(now).unwrap().starts_with("~ "));
        assert_eq!(banter.sings(now + 1.0), None);
        assert!(banter.sings(now + LINE).is_some());

        let mut told: Vec<_> = (0..IDLE.len()).map(|_| banter.pick(IDLE)).collect();
        told.sort_unstable();
        told.dedup();
        assert_eq!(told.len(), IDLE.len());
    }
}
