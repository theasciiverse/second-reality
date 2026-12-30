//! The order of the parts, their music and their times.

use std::sync::OnceLock;

use crate::canvas::Canvas;
use crate::cells;
use crate::mosaic;
use crate::parts::balls::Balls;
use crate::parts::bars::Bar;
use crate::parts::blast::Blast;
use crate::parts::circles::Circles;
use crate::parts::city::City;
use crate::parts::credits::Credits;
use crate::parts::cube::Cube;
use crate::parts::ending::Ending;
use crate::parts::forest::Forest;
use crate::parts::glenz::Glenz;
use crate::parts::jelly::Jelly;
use crate::parts::lens::Lens;
use crate::parts::logo::Logo;
use crate::parts::mirror::Mirror;
use crate::parts::plasma::Plasma;
use crate::parts::scroller::Scroller;
use crate::parts::ships::Ships;
use crate::parts::stars::Stars;
use crate::parts::titles::Titles;
use crate::parts::tunnel::Tunnel;
use crate::parts::turning::Turning;
use crate::parts::waves::Waves;
use crate::parts::{FRAMES, Kind, Part, blast, ending, logo as emblem, mirror as glass, tunnel};
use crate::s3m::{Module, Player, Position, RATE, Score};
use crate::text::Grid;

/// The two modules: the opening, city and end by Skaven, the rest by Purple
/// Motion.
pub fn modules() -> &'static [Module; 2] {
    static MODULES: OnceLock<[Module; 2]> = OnceLock::new();
    MODULES.get_or_init(|| {
        [
            Module::load(include_bytes!("../data/music0.s3m")),
            Module::load(include_bytes!("../data/music1.s3m")),
        ]
    })
}

/// Music as the original starts it: a module, and the place in its order list.
/// Between two of these it is cut; within one it plays on through the parts.
const TUNES: [(usize, usize); 4] = [OPENING, DANCE, TOWN, HIDDEN];
const OPENING: (usize, usize) = (0, 0);
const DANCE: (usize, usize) = (1, 0);
const TOWN: (usize, usize) = (0, 18);
const HIDDEN: (usize, usize) = (0, 70);

/// Parts of one tune that follow each other within this many seconds share
/// its music without a cut; the part before stays on screen until then.
const BREATH: f64 = 1.0;

/// A stretch of the show with music that runs through.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    pub start: f64,
    pub end: f64,
    /// The tune's number and how far into it the stretch begins.
    tune: usize,
    from: f64,
}

pub struct Entry {
    pub name: &'static str,
    pub start: f64,
    part: Box<dyn Part>,
    /// The chosen look.
    look: usize,
}

pub struct Show {
    pub entries: Vec<Entry>,
    pub stretches: Vec<Stretch>,
    scores: [Score; TUNES.len()],
    pub length: f64,
}

/// A part with its place in the music: tune, begin and end in seconds.
type Place = (&'static str, (usize, usize), f64, f64, Box<dyn Part>);

impl Show {
    pub fn new() -> Self {
        let scores = TUNES.map(|(module, order)| Score::new(&modules()[module], order));
        let [opening, dance, town, _] = &scores;

        let bang = opening.time_of(13, 0);
        // The second module's first mark is after order 2; the title closes
        // 19 rows before it.
        let close = dance.time_of(2, 64 - 19);
        let tunnel = dance.time_of(13, 64 - 15);
        let circles = dance.time_of(18, 64 - 4);
        // The two sets of rings go into white 925 ticks later.
        let flash = dance.after_ticks(circles, 925.0) - circles;
        let bars = dance.time_of(24, 63);
        let forest = dance.time_of(42, 1);
        let lens = forest + Forest::length(dance, forest);
        // The ball falls 20 rows before a mark, the turning follows it.
        let ball = dance.time_of(48, 64 - 20);
        let turning = ball + Lens::LENGTH / FRAMES;
        let plasma = dance.time_of(62, 0);
        let cube = dance.time_of(68, 13);
        // The picture comes in when the waves of the part before end, and is
        // let go four rows after the last mark.
        let jelly = dance.time_of(96, 64 - 7);
        let release = dance.time_of(98, 4) - jelly;
        // Every part leaves when its music says that the next mark comes.
        let balls = dance.time_of(75, 64 - 4);
        let mirror = dance.time_of(86, 64 - 3);
        let waves = dance.time_of(91, 64 - 11) + glass::FADE_OUT / FRAMES;
        let city = City::new(town);
        let logo = city.length();
        let credits = town.time_of(28, 0) + emblem::FADE_OUT;
        let people = Credits::new();
        let scroller = credits + people.length();
        let text = Scroller::new();
        let over = scroller + text.length();
        let ending = Stars::length();

        // The end of a part matters only where the next one does not follow.
        let parts: Vec<Place> = vec![
            ("Titles", OPENING, 0.0, bang, Box::new(Titles::new(opening))),
            (
                "Ships",
                OPENING,
                opening.time_of(11, 47),
                bang,
                Box::new(Ships::new()),
            ),
            (
                "Explosion",
                OPENING,
                bang,
                bang + blast::LENGTH,
                Box::new(Blast::new()),
            ),
            (
                "Glass bodies",
                DANCE,
                close,
                tunnel,
                Box::new(Glenz::new(dance, close)),
            ),
            (
                "Dot tunnel",
                DANCE,
                tunnel,
                tunnel + tunnel::LENGTH as f64 / FRAMES,
                Box::new(Tunnel::new()),
            ),
            (
                "Circles",
                DANCE,
                circles,
                bars,
                Box::new(Circles::new(flash)),
            ),
            (
                "Bars and troll",
                DANCE,
                bars,
                forest,
                Box::new(Bar::new(dance, bars)),
            ),
            (
                "Forest scroller",
                DANCE,
                forest,
                lens,
                Box::new(Forest::new(dance, forest)),
            ),
            (
                "Lens",
                DANCE,
                lens,
                turning,
                Box::new(Lens::new(ball - lens)),
            ),
            (
                "Rotozoomer",
                DANCE,
                turning,
                plasma,
                Box::new(Turning::new()),
            ),
            (
                "Plasma",
                DANCE,
                plasma,
                cube,
                Box::new(Plasma::new(dance, plasma)),
            ),
            ("Plasma cube", DANCE, cube, balls, Box::new(Cube::new())),
            ("Vector balls", DANCE, balls, mirror, Box::new(Balls::new())),
            (
                "Mirror balls",
                DANCE,
                mirror,
                waves,
                Box::new(Mirror::new(dance, mirror)),
            ),
            (
                "Sine field",
                DANCE,
                waves,
                jelly,
                Box::new(Waves::new(dance, waves)),
            ),
            (
                "Jumping picture",
                DANCE,
                jelly,
                jelly + Jelly::length(release),
                Box::new(Jelly::new(release)),
            ),
            ("City", TOWN, 0.0, logo, Box::new(city)),
            (
                "End logo",
                TOWN,
                logo,
                credits,
                Box::new(Logo::new(town, logo)),
            ),
            ("Credits", TOWN, credits, scroller, Box::new(people)),
            ("End scroller", TOWN, scroller, over, Box::new(text)),
            ("Hidden part", HIDDEN, 0.0, ending, Box::new(Stars::new())),
            (
                "End",
                HIDDEN,
                ending,
                ending + ending::LENGTH,
                Box::new(Ending::new()),
            ),
        ];
        let mut stretches: Vec<Stretch> = Vec::new();
        let mut entries = Vec::new();
        let mut last = None;
        for (name, place, begin, end, part) in parts {
            let tune = TUNES
                .iter()
                .position(|tune| *tune == place)
                .expect("a tune of the show");
            let follows =
                last.is_some_and(|(before, over)| before == tune && begin <= over + BREATH);
            if !follows {
                let start = stretches.last().map_or(0.0, |s| s.end);
                // A tune begins at its beginning, also when its first part
                // waits for a mark.
                let from = if last.is_some_and(|(before, _)| before == tune) {
                    begin
                } else {
                    0.0
                };
                stretches.push(Stretch {
                    start,
                    end: start,
                    tune,
                    from,
                });
            }
            let stretch = stretches.last_mut().expect("just made");
            stretch.end = stretch.end.max(stretch.start + end - stretch.from);
            entries.push(Entry {
                name,
                start: stretch.start + begin - stretch.from,
                part,
                look: 0,
            });
            last = Some((tune, end));
        }
        Self {
            entries,
            length: stretches.last().map_or(0.0, |s| s.end),
            stretches,
            scores,
        }
    }

    /// The part on screen at `time`.
    pub fn current(&self, time: f64) -> usize {
        self.entries
            .partition_point(|entry| entry.start <= time)
            .max(1)
            - 1
    }

    pub fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        let current = self.current(time);
        let entry = &mut self.entries[current];
        canvas.kind = entry.part.looks()[entry.look].0;
        entry.part.draw((time - entry.start).max(0.0), canvas);
    }

    /// Draws the picture at `time` and puts it into characters.
    pub fn picture(&mut self, time: f64, canvas: &mut Canvas, grid: &mut Grid) {
        self.draw(time, canvas);
        self.put(self.current(time), canvas, grid);
        grid.settle();
    }

    /// Puts what part `current` has drawn into characters.
    pub fn put(&mut self, current: usize, canvas: &Canvas, grid: &mut Grid) {
        match canvas.kind {
            Kind::Mosaic => mosaic::picture(grid, canvas),
            Kind::Blocks => cells::blocks(canvas, grid),
            _ => self.entries[current].part.text(canvas, grid),
        }
    }

    /// Chooses a look for every part that has it.
    pub fn set_looks(&mut self, kind: Kind) {
        for entry in &mut self.entries {
            let looks = entry.part.looks();
            entry.look = looks.iter().position(|look| look.0 == kind).unwrap_or(0);
        }
    }

    /// The next look of the part at `time`.
    pub fn turn_look(&mut self, time: f64) {
        let current = self.current(time);
        let entry = &mut self.entries[current];
        entry.look = (entry.look + 1) % entry.part.looks().len();
    }

    /// What the part at `time` is made of, and why.
    pub fn line(&self, time: f64) -> &'static str {
        let entry = &self.entries[self.current(time)];
        entry.part.looks()[entry.look].1
    }

    pub fn position(&self, time: f64) -> (usize, Position) {
        let stretch = self.stretches[stretch_at(&self.stretches, time)];
        (
            TUNES[stretch.tune].0,
            self.scores[stretch.tune].position(stretch.from + time - stretch.start),
        )
    }
}

fn stretch_at(stretches: &[Stretch], time: f64) -> usize {
    stretches.partition_point(|s| s.start <= time).max(1) - 1
}

/// The music from where a stretch begins.
fn player(stretch: Stretch) -> Player<'static> {
    let (module, order) = TUNES[stretch.tune];
    let mut player = Player::new(&modules()[module], order);
    player.skip(stretch.from);
    player
}

/// The show's sound, from any place on.
pub struct Tape {
    stretches: Vec<Stretch>,
    current: usize,
    player: Player<'static>,
    /// Samples since the show's start.
    at: u64,
}

/// Seconds over which a stretch of music goes out.
const FADE: f64 = 0.03;
const LAST_FADE: f64 = 4.0;
/// Brings the loudest place of the music just under full scale.
const GAIN: f32 = 0.35;

impl Tape {
    pub fn new(stretches: Vec<Stretch>) -> Self {
        Self {
            player: player(stretches[0]),
            stretches,
            current: 0,
            at: 0,
        }
    }

    pub fn time(&self) -> f64 {
        self.at as f64 / f64::from(RATE)
    }

    pub fn seek(&mut self, time: f64) {
        let time = time.max(0.0);
        let near = time >= self.time() && time < self.time() + 1.0;
        if !near {
            self.open(stretch_at(&self.stretches, time));
            // The last moment is played, so that volumes have settled.
            let skipped = time - self.time() - 0.5;
            if skipped > 0.0 {
                self.at += self.player.skip(skipped);
            }
        }
        let mut waste = [0.0; 2048];
        while self.time() < time {
            self.render(&mut waste);
        }
    }

    fn open(&mut self, stretch: usize) {
        self.current = stretch;
        let s = self.stretches[stretch];
        self.player = player(s);
        self.at = (s.start * f64::from(RATE)) as u64;
    }

    pub fn render(&mut self, out: &mut [f32]) {
        let next = stretch_at(&self.stretches, self.time());
        if next > self.current {
            self.open(next);
        }
        self.player.render(out);
        let end = self.stretches[self.current].end;
        let last = self.current + 1 == self.stretches.len();
        let fade = if last { LAST_FADE } else { FADE };
        for (i, frame) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let time = (self.at + i as u64) as f64 / f64::from(RATE);
            let gain = GAIN * ((end - time) / fade).clamp(0.0, 1.0) as f32;
            *frame = frame.map(|v| v * gain);
        }
        self.at += out.len() as u64 / 2;
    }
}
