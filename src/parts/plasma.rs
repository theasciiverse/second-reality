//! Two plasmas in one, with new colours to the music. From PLZPART/PLZ.C and
//! PLZA.ASM by Wildfire.

use std::f64::consts::TAU;

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Rgb, WHITE, blend, vga};
use crate::glyphs::{Set, dither};
use crate::s3m::Score;
use crate::text::{self, Cell, Grid, brightness};

/// Lines of the 400-line screen that the plasma fills.
const LINES: f32 = 280.0;
/// Ticks of the music at which the picture drops out.
const CHANGES: [f64; 3] = [723.0, 1491.0, 1875.0];
const DROP: f64 = 64.0;
const LOOKS: usize = CHANGES.len();

/// Start of the waves' phases for each look, plasma one and plasma two, and
/// what each phase gains per picture.
const STARTS: [[i32; 8]; LOOKS] = [
    [1000, 2000, 3000, 4000, 3500, 2300, 3900, 3670],
    [1000, 2000, 4000, 4000, 1500, 2300, 3900, 1670],
    [3500, 1000, 3000, 1000, 3500, 3300, 2900, 2670],
];
const SPEEDS: [i32; 8] = [-1, -2, 2, 3, -3, -2, 1, 2];

const TELL: [Look; 3] = [
    (
        Kind::First,
        "Plasma: two in one, the paper and the letters that flow over it.",
    ),
    (
        Kind::Second,
        "Plasma: both added up, in the four shades every terminal has.",
    ),
    (
        Kind::Blocks,
        "Plasma: blocks, the picture of the first version.",
    ),
];
/// A set of characters for each look of the music.
const FLOWS: [&str; LOOKS] = [" .:~=+*oxXO8#", " '-~/<vYVXHN", " .:;!|/([{IHM"];

/// The state of one picture.
#[derive(Clone, Copy)]
struct Now {
    look: usize,
    phase: [i32; 8],
    shift: f32,
    fade: (Rgb, f32),
}

pub struct Plasma {
    flows: [Set; LOOKS],
    shades: Set,
    now: Option<Now>,
    colour: Vec<u8>,
    slow: Vec<i32>,
    wide: Vec<i32>,
    looks: [Vec<Rgb>; LOOKS],
    /// When the drops start, in seconds.
    changes: [f64; LOOKS],
}

/// A sine with two overtones, given as how often they swing and how far.
fn wave(overtones: [(f64, f64); 2], size: f64) -> Vec<i32> {
    (0..4096)
        .map(|a| {
            let angle = f64::from(a) * TAU / 4096.0;
            let extra: f64 = overtones
                .iter()
                .map(|(n, high)| (angle * n).sin() * high)
                .sum();
            ((angle.sin() * 55.0 + extra + 64.0) * size) as i32
        })
        .collect()
}

/// The palettes: four ramps of 64 colours each.
fn looks() -> [Vec<Rgb>; LOOKS] {
    let ramp = |a: usize| match a {
        0 => 0,
        a => ((a as f64 * TAU / 128.0 + std::f64::consts::PI).cos() * 31.0 + 32.0) as i32,
    };
    let build = |colour: &dyn Fn(usize, usize) -> [i32; 3]| {
        let mut out: Vec<Rgb> = (0..256).map(|i| colour(i / 64, i % 64).map(vga)).collect();
        out[0] = BLACK;
        out
    };
    let r = ramp;
    [
        build(&|part, a| match part {
            0 => [r(a), 0, 0],
            1 => [r(63 - a), 0, 0],
            2 => [0, 0, r(a)],
            _ => [r(a), 0, r(63 - a)],
        }),
        build(&|part, a| match part {
            0 => [r(a), 0, 0],
            1 => [r(63 - a), 0, r(a)],
            2 => [0, r(a), r(63 - a)],
            _ => [r(a), r(63), r(a)],
        }),
        build(&|part, a| match part {
            1 => [r(a) / 2; 3],
            2 => [r(63 - a) / 2; 3],
            _ => [0; 3],
        }),
    ]
}

impl Plasma {
    /// `start`: when the part begins in the music.
    pub fn new(score: &Score, start: f64) -> Self {
        Self {
            flows: FLOWS.map(Set::ramp),
            shades: Set::ramp(" ░▒▓█"),
            now: None,
            colour: wave([(6.0, 5.0), (21.0, 4.0)], 1.0)
                .iter()
                .map(|v| *v as u8)
                .collect(),
            slow: wave([(5.0, 8.0), (15.0, 2.0)], 8.0),
            wide: wave([(4.0, 5.0), (17.0, 3.0)], 16.0),
            looks: looks(),
            changes: CHANGES.map(|ticks| score.after_ticks(start, ticks) - start),
        }
    }

    fn value(&self, phase: &[i32; 8], first: usize, column: f32, line: f32) -> u8 {
        let c = |i: usize| phase[first + i];
        let at = |table: &[i32], place: f32| table[(place as i32 & 4095) as usize];
        let a = at(&self.wide, line + c(1) as f32 - 4.0 * column + 320.0);
        let b = at(&self.slow, line + c(3) as f32 + 48.0 * column);
        let one = c(0) as f32 + 40.0 * column + a as f32;
        let two = (c(2) + 320 + b) as f32 + 2.0 * line - 4.0 * column;
        let pick = |place: f32| self.colour[(place as i32 & 4095) as usize];
        pick(one).wrapping_add(pick(two))
    }
}

impl Plasma {
    fn at(&self, time: f64) -> Option<Now> {
        let drop = DROP / FRAMES;
        let look = self
            .changes
            .iter()
            .filter(|change| time >= **change + drop)
            .count();
        if look >= LOOKS {
            return None;
        }
        let start = if look == 0 {
            0.0
        } else {
            self.changes[look - 1] + drop
        };
        let since = (time - start) * FRAMES;
        let fallen = ((time - self.changes[look]) * FRAMES).max(0.0) as f32;
        Some(Now {
            look,
            phase: std::array::from_fn(|i| {
                (STARTS[look][i] + (f64::from(SPEEDS[i]) * since) as i32) & 4095
            }),
            shift: fallen * fallen / 4.0 * 43.0 / 128.0,
            fade: if look == 0 {
                (WHITE, 1.0 - (since / 128.0) as f32)
            } else {
                (BLACK, 1.0 - (since / 32.0) as f32)
            },
        })
    }

    /// The colours of both plasmas at a place of the canvas.
    fn colours(&self, now: &Now, canvas: &Canvas, x: f32, y: f32) -> Option<[Rgb; 2]> {
        let line_height = canvas.h as f32 / LINES;
        // Four pixels of 320 across are a column; a line is 0.6 pixels high.
        let column_width = line_height / 0.6 * 4.0;
        let line = y / line_height - now.shift;
        let column = (x - canvas.w as f32 / 2.0) / column_width + 42.0;
        (line >= 0.0).then(|| {
            [0, 4].map(|first| {
                self.looks[now.look][usize::from(self.value(&now.phase, first, column, line))]
            })
        })
    }

    /// One plasma is the paper, the other the ink; its light also picks the
    /// character.
    fn flow(&self, now: &Now, canvas: &Canvas, grid: &mut Grid) {
        let (wide, high) = canvas.cell();
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let (mut one, mut two) = ([0u32; 3], [0u32; 3]);
                let mut found = 0;
                for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let x = (col as f32 + dx) * wide as f32;
                    let y = (row as f32 + dy) * high as f32;
                    if let Some([a, b]) = self.colours(now, canvas, x, y) {
                        found += 1;
                        for i in 0..3 {
                            one[i] += u32::from(a[i]);
                            two[i] += u32::from(b[i]);
                        }
                    }
                }
                if found < 2 {
                    grid.set(col, row, text::EMPTY);
                    continue;
                }
                let one = one.map(|v| (v / found) as u8);
                let two = two.map(|v| (v / found) as u8);
                let old = grid.old(col, row).glyph;
                let light = two.iter().copied().max().unwrap_or(0);
                let glyph = self.flows[now.look].tone(
                    f32::from(light) / 255.0,
                    dither(col, row) * 0.8,
                    old,
                );
                let (to, part) = now.fade;
                let cell = if grid.plain() {
                    Cell {
                        glyph: glyph.char,
                        ink: text::strength(one.map(|v| v.max(60))),
                        paper: BLACK,
                    }
                } else {
                    let ink = two.map(|v| v.saturating_add(60));
                    let paper = blend(BLACK, one, 0.62);
                    Cell {
                        glyph: glyph.char,
                        ink: blend(ink, to, part),
                        paper: blend(paper, to, part),
                    }
                };
                grid.set(col, row, cell);
            }
        }
    }

    /// The canvas in shades: ink at full strength, the shade gives the light.
    fn shade(&self, canvas: &Canvas, grid: &mut Grid) {
        let window = text::Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let colour = window.mean(col, row);
                let most = colour.iter().copied().max().unwrap_or(0);
                let light = if grid.plain() {
                    brightness(colour) * 1.5
                } else {
                    f32::from(most) / 255.0
                };
                let old = grid.old(col, row).glyph;
                let glyph = self.shades.tone(light, dither(col, row), old);
                let gain = 255.0 / f32::from(most.max(1));
                let ink = colour.map(|v| (f32::from(v) * gain) as u8);
                let cell = Cell {
                    glyph: glyph.char,
                    ink: if grid.plain() { text::NORMAL } else { ink },
                    paper: BLACK,
                };
                grid.set(col, row, cell);
            }
        }
    }
}

impl Part for Plasma {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        self.now = self.at(time);
        let Some(now) = self.now else {
            return;
        };
        if canvas.kind == Kind::First {
            // The characters are made straight from the formulas.
            return;
        }
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let colours = self.colours(&now, canvas, x as f32 + 0.5, y as f32 + 0.5);
                if let Some([one, two]) = colours {
                    canvas.px[y * canvas.w + x] = std::array::from_fn(|i| {
                        ((u16::from(one[i]) + u16::from(two[i])) / 2) as u8
                    });
                }
            }
        }
        canvas.fade(now.fade.0, now.fade.1);
    }

    fn looks(&self) -> &'static [Look] {
        &TELL
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        match self.now {
            Some(now) if canvas.kind == Kind::First => self.flow(&now, canvas, grid),
            _ => self.shade(canvas, grid),
        }
    }
}
