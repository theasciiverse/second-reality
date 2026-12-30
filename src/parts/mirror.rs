//! A burning sword flies over water, mirrored in two balls. From
//! WATER/DEMO.PAS by Trug, who had every pixel's ray traced beforehand; the
//! sword is Pixel's.

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Image, Picture, Rgb};
use crate::glyphs::Set;
use crate::s3m::Score;
use crate::text::{self, Edges, Grid, Style, Window};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Mirror balls: waves are ~, glass is o, fire is *, in the mirrors too.",
    ),
    (
        Kind::Second,
        "Mirror balls: only the sword and its mirror images, built of SWORD.",
    ),
    (
        Kind::Mosaic,
        "Mirror balls: Mosaic, blocks and wedges, closest to the ray tracing.",
    ),
    (
        Kind::Blocks,
        "Mirror balls: blocks, soft light and no edges.",
    ),
];

/// The strip on which the sword flies, in its own pixels.
const STRIP: usize = 158;
const HIGH: usize = 34;
/// Pictures in which the light comes and goes.
const FADE_IN: f64 = 126.0;
pub const FADE_OUT: f64 = 64.0;
/// Pictures until the sword has moved by one of its pixels.
const SLOWNESS: f64 = 3.0;
/// The balls of the picture: centre and radius in its coordinates. Measured
/// on the picture, for the source has no numbers for them.
const BALLS: [(f32, f32, f32); 2] = [(248.0, 30.0, 67.0), (306.0, 187.0, 106.0)];

/// What a place is made of, as marks on the canvas.
const WATER: u16 = 1;
const GLASS: u16 = 2;
const FIRE: u16 = 3;
const STEEL: u16 = 4;

/// What a canvas pixel shows whatever the sword does.
#[derive(Clone, Copy, Default)]
struct Spot {
    rgb: Rgb,
    mark: u16,
    seen: Option<(f32, f32)>,
}

pub struct Mirror {
    water: Image,
    sword: Image,
    /// The place on the strip that is seen in every pixel of the picture.
    seen: Vec<Option<(f32, f32)>>,
    /// The still picture for one size of canvas.
    spots: Vec<Spot>,
    size: (usize, usize),
    sets: [Set; 4],
    word: Set,
    fade_in: f64,
    start: f64,
    fade_out: f64,
    /// How far the sword has come.
    shift: f32,
    light: f32,
}

/// The strip's pixels are listed with the places where they are seen, in
/// three passes that the original drew one after the other.
fn places() -> Vec<Option<(f32, f32)>> {
    let words: Vec<u16> = include_bytes!("../../data/mirror.dat")
        .as_chunks::<2>()
        .0
        .iter()
        .map(|w| u16::from_le_bytes(*w))
        .collect();
    let mut seen = vec![None; 320 * 200];
    let mut at = 0;
    for pass in 0..3 {
        for i in 0..STRIP * HIGH {
            let count = usize::from(words[at]);
            for place in &words[at + 1..=at + count] {
                // The later a pass comes, the further ahead are its places.
                let across = (i % STRIP) as f32 + (2 - pass) as f32 / 3.0;
                if let Some(entry) = seen.get_mut(usize::from(*place)) {
                    *entry = Some((across, (i / STRIP) as f32));
                }
            }
            at += count + 1;
        }
    }
    seen
}

impl Mirror {
    /// `begin`: when the part starts in the music.
    pub fn new(score: &Score, begin: f64) -> Self {
        Self {
            water: Picture::load(include_bytes!("../../data/water.pic")).rgb(),
            sword: Picture::load(include_bytes!("../../data/sword.pic")).rgb(),
            seen: places(),
            spots: Vec::new(),
            size: (0, 0),
            sets: [" .-~=", " .:coO0", ".^*%#", ".:|!H#"].map(Set::ramp),
            word: Set::new("SWORD"),
            fade_in: score.time_of(88, 0) - begin,
            start: score.time_of(89, 16) - begin,
            fade_out: score.time_of(91, 64 - 11) - begin,
            shift: 0.0,
            light: 0.0,
        }
    }

    /// The sword's colour at a place of the picture; black is no sword.
    fn sword(&self, seen: Option<(f32, f32)>) -> Option<(Rgb, f32)> {
        let (across, line) = seen?;
        let x = across + self.shift - STRIP as f32;
        if !(0.0..self.sword.w as f32).contains(&x) {
            return None;
        }
        let rgb = self.sword.sample(x + 0.5, line + 0.5);
        rgb.iter().any(|v| *v > 24).then_some((rgb, x))
    }

    fn prepare(&mut self, canvas: &Canvas) {
        let view = canvas.view(0.0, 200.0);
        self.size = (canvas.w, canvas.h);
        self.spots.clear();
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let [u, v] = view.back(x, y);
                if !(0.0..320.0).contains(&u) || !(0.0..200.0).contains(&v) {
                    self.spots.push(Spot::default());
                    continue;
                }
                let ball = BALLS.iter().any(|(cx, cy, r)| {
                    let (dx, dy) = ((u - cx) / r, (v - cy) * 1.2 / r);
                    dx * dx + dy * dy < 1.0
                });
                self.spots.push(Spot {
                    rgb: self.water.sample(u, v),
                    mark: if ball { GLASS } else { WATER },
                    seen: self.seen[v as usize * 320 + u as usize],
                });
            }
        }
    }

    fn style<'a>(&self, tones: &'a Set, glow: bool) -> Style<'a> {
        Style {
            tones,
            edges: Edges::Tones,
            // Still water keeps its paper, or its dither would show as a grid.
            paper: if glow { [0.4, 0.9] } else { [0.85, 1.0] },
            print: 2.0,
            full: if glow { 0.6 } else { 0.35 },
            dither: 0.6,
            edge: 1.0,
        }
    }
}

impl Part for Mirror {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let since = (time - self.fade_in) * FRAMES / FADE_IN;
        let gone = (time - self.fade_out) * FRAMES / FADE_OUT;
        self.light = since.min(1.0 - gone).clamp(0.0, 1.0) as f32;
        self.shift = ((time - self.start) * FRAMES / SLOWNESS).max(0.0) as f32;
        if self.light <= 0.0 {
            return;
        }
        if self.size != (canvas.w, canvas.h) {
            self.prepare(canvas);
        }
        for (at, spot) in self.spots.iter().enumerate() {
            (canvas.px[at], canvas.marks[at]) = match self.sword(spot.seen) {
                Some((rgb, _)) if rgb[0] > rgb[2].saturating_add(40) => (rgb, FIRE),
                Some((rgb, _)) => (rgb, STEEL),
                None => (spot.rgb, spot.mark),
            };
        }
        canvas.fade(BLACK, 1.0 - self.light);
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        let window = Window::new(canvas);
        let (wide, high) = canvas.cell();
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let (_, mark) = window.mark(col, row);
                if mark == 0 {
                    grid.set(col, row, text::EMPTY);
                    continue;
                }
                let glow = mark >= FIRE;
                let set = &self.sets[usize::from(mark) - 1];
                let style = self.style(set, glow);
                text::picture_cell(grid, &window, col, row, &style);
                if canvas.kind == Kind::First {
                    continue;
                }
                let spot = (row * high + high / 2) * canvas.w + col * wide + wide / 2;
                let mut cell = grid.cells[row * grid.cols + col];
                cell.glyph = match self.sword(self.spots[spot].seen) {
                    // The word goes along with the sword, a letter every
                    // sixth of its pixels.
                    Some((_, x)) if glow => {
                        let letters = &self.word.glyphs;
                        letters[(x / 6.0) as usize % letters.len()].char
                    }
                    _ if glow => '.',
                    // Without colour the paper alone would show nothing.
                    _ if grid.plain() => cell.glyph,
                    _ => ' ',
                };
                grid.set(col, row, cell);
            }
        }
    }
}
