//! The order of the parts, their music and their times.

use std::sync::OnceLock;

use crate::canvas::Canvas;
use crate::parts::blast::Blast;
use crate::parts::city::City;
use crate::parts::cube::Cube;
use crate::parts::ending::Ending;
use crate::parts::glenz::Glenz;
use crate::parts::plasma::Plasma;
use crate::parts::ships::Ships;
use crate::parts::titles::Titles;
use crate::parts::tunnel::Tunnel;
use crate::parts::{FRAMES, Part, blast, ending, tunnel};
use crate::s3m::{Module, Player, Position, RATE, Score};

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
        let city = City::new(&town);
        let ending = city.length();

        let starts: [(usize, usize, f64); 4] = [
            (0, 0, bang + blast::LENGTH),
            (1, 0, tunnel_start + tunnel::LENGTH as f64 / FRAMES),
            (1, 62, colours.time_of(75, 64 - 4)),
            (0, 18, ending + ending::LENGTH),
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
            ("City", 3, 0.0, Box::new(city)),
            ("End", 3, ending, Box::new(Ending::new())),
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
                })
                .collect(),
            stretches,
            scores: vec![opening, dance, colours, town],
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
        entry.part.draw((time - start).max(0.0), canvas);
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
