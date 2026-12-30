//! The order of the parts, their music and their times.

use std::sync::OnceLock;

use crate::canvas::Canvas;
use crate::cells;
use crate::mosaic;
use crate::parts::balls::Balls;
use crate::parts::blast::Blast;
use crate::parts::city::City;
use crate::parts::credits::Credits;
use crate::parts::cube::Cube;
use crate::parts::ending::Ending;
use crate::parts::glenz::Glenz;
use crate::parts::logo::Logo;
use crate::parts::mirror::Mirror;
use crate::parts::plasma::Plasma;
use crate::parts::scroller::Scroller;
use crate::parts::ships::Ships;
use crate::parts::stars::Stars;
use crate::parts::titles::Titles;
use crate::parts::tunnel::Tunnel;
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

/// A stretch of the show with music that starts at one place in a module.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    pub start: f64,
    pub end: f64,
    pub module: usize,
    pub order: usize,
}

pub struct Entry {
    pub name: &'static str,
    pub start: f64,
    /// Which stretch of music it belongs to and when it begins there.
    stretch: usize,
    begin: f64,
    part: Box<dyn Part>,
    /// The chosen look.
    look: usize,
}

pub struct Show {
    pub entries: Vec<Entry>,
    pub stretches: Vec<Stretch>,
    scores: Vec<Score>,
    pub length: f64,
}

impl Show {
    pub fn new() -> Self {
        let [first, second] = modules();
        let opening = Score::new(first, 0);
        let dance = Score::new(second, 0);
        let colours = Score::new(second, 62);
        let town = Score::new(first, 18);

        let bang = opening.time_of(13, 0);
        // The second module's first mark is after order 2; the title closes
        // 19 rows before it.
        let close = dance.time_of(2, 64 - 19);
        let tunnel_start = dance.time_of(13, 64 - 15);
        let cube = colours.time_of(68, 13);
        // Every part leaves when its music says that the next mark comes.
        let balls = colours.time_of(75, 64 - 4);
        let mirror = colours.time_of(86, 64 - 3);
        let waves = colours.time_of(91, 64 - 11) + glass::FADE_OUT / FRAMES;
        let city = City::new(&town);
        let logo = city.length();
        let credits = town.time_of(28, 0) + emblem::FADE_OUT;
        let people = Credits::new();
        let scroller = credits + people.length();
        let text = Scroller::new();
        // The hidden part has music of its own.
        let hidden = Score::new(first, 70);

        let starts: [(usize, usize, f64); 5] = [
            (0, 0, bang + blast::LENGTH),
            (1, 0, tunnel_start + tunnel::LENGTH as f64 / FRAMES),
            (1, 62, colours.time_of(96, 64 - 8)),
            (0, 18, scroller + text.length()),
            (0, 70, Stars::length() + ending::LENGTH),
        ];
        let mut stretches = Vec::new();
        let mut at = 0.0;
        for (module, order, length) in starts {
            stretches.push(Stretch {
                start: at,
                end: at + length,
                module,
                order,
            });
            at += length;
        }
        let parts: Vec<(&'static str, usize, f64, Box<dyn Part>)> = vec![
            ("Titles", 0, 0.0, Box::new(Titles::new(&opening))),
            ("Ships", 0, opening.time_of(11, 47), Box::new(Ships::new())),
            ("Explosion", 0, bang, Box::new(Blast::new())),
            (
                "Glass bodies",
                1,
                close,
                Box::new(Glenz::new(&dance, close)),
            ),
            ("Dot tunnel", 1, tunnel_start, Box::new(Tunnel::new())),
            ("Plasma", 2, 0.0, Box::new(Plasma::new(&colours))),
            ("Plasma cube", 2, cube, Box::new(Cube::new())),
            ("Vector balls", 2, balls, Box::new(Balls::new())),
            (
                "Mirror balls",
                2,
                mirror,
                Box::new(Mirror::new(&colours, mirror)),
            ),
            (
                "Sine field",
                2,
                waves,
                Box::new(Waves::new(&colours, waves)),
            ),
            ("City", 3, 0.0, Box::new(city)),
            ("End logo", 3, logo, Box::new(Logo::new(&town, logo))),
            ("Credits", 3, credits, Box::new(people)),
            ("End scroller", 3, scroller, Box::new(text)),
            ("Hidden part", 4, 0.0, Box::new(Stars::new())),
            ("End", 4, Stars::length(), Box::new(Ending::new())),
        ];
        Self {
            entries: parts
                .into_iter()
                .map(|(name, stretch, begin, part)| Entry {
                    name,
                    start: stretches[stretch].start + begin,
                    stretch,
                    begin,
                    part,
                    look: 0,
                })
                .collect(),
            stretches,
            scores: vec![opening, dance, colours, town, hidden],
            length: at,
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
        let start = self.stretches[entry.stretch].start + entry.begin;
        canvas.kind = entry.part.looks()[entry.look].0;
        entry.part.draw((time - start).max(0.0), canvas);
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
        let n = stretch_at(&self.stretches, time);
        let stretch = self.stretches[n];
        (
            stretch.module,
            self.scores[n].position(time - stretch.start),
        )
    }
}

fn stretch_at(stretches: &[Stretch], time: f64) -> usize {
    stretches.partition_point(|s| s.start <= time).max(1) - 1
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
const GAIN: f32 = 0.36;

impl Tape {
    pub fn new(stretches: Vec<Stretch>) -> Self {
        Self {
            player: Player::new(&modules()[stretches[0].module], stretches[0].order),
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
        }
        let mut waste = [0.0; 2048];
        while self.time() < time {
            self.render(&mut waste);
        }
    }

    fn open(&mut self, stretch: usize) {
        self.current = stretch;
        let s = self.stretches[stretch];
        self.player = Player::new(&modules()[s.module], s.order);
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
