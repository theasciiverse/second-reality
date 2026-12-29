//! Two plasmas in one, with new colours to the music. From PLZPART/PLZ.C and
//! PLZA.ASM by Wildfire.

use std::f64::consts::TAU;

use super::{FRAMES, Part};
use crate::canvas::{BLACK, Canvas, Rgb, WHITE, vga};
use crate::s3m::Score;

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

pub struct Plasma {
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
    pub fn new(score: &Score) -> Self {
        Self {
            colour: wave([(6.0, 5.0), (21.0, 4.0)], 1.0)
                .iter()
                .map(|v| *v as u8)
                .collect(),
            slow: wave([(5.0, 8.0), (15.0, 2.0)], 8.0),
            wide: wave([(4.0, 5.0), (17.0, 3.0)], 16.0),
            looks: looks(),
            changes: CHANGES.map(|ticks| score.after_ticks(0.0, ticks)),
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

impl Part for Plasma {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let drop = DROP / FRAMES;
        let look = self
            .changes
            .iter()
            .filter(|change| time >= **change + drop)
            .count();
        if look >= LOOKS {
            return;
        }
        let start = if look == 0 {
            0.0
        } else {
            self.changes[look - 1] + drop
        };
        let since = (time - start) * FRAMES;
        let phase: [i32; 8] = std::array::from_fn(|i| {
            (STARTS[look][i] + (f64::from(SPEEDS[i]) * since) as i32) & 4095
        });
        let fallen = ((time - self.changes[look]) * FRAMES).max(0.0) as f32;
        let shift = fallen * fallen / 4.0 * 43.0 / 128.0;
        let line_height = canvas.h as f32 / LINES;
        // Four pixels of 320 across are a column; a line is 0.6 pixels high.
        let column_width = line_height / 0.6 * 4.0;
        let colours = &self.looks[look];
        for y in 0..canvas.h {
            let line = (y as f32 + 0.5) / line_height - shift;
            if line < 0.0 {
                continue;
            }
            for x in 0..canvas.w {
                let column = (x as f32 + 0.5 - canvas.w as f32 / 2.0) / column_width + 42.0;
                let one = colours[usize::from(self.value(&phase, 0, column, line))];
                let two = colours[usize::from(self.value(&phase, 4, column, line))];
                canvas.px[y * canvas.w + x] =
                    std::array::from_fn(|i| ((u16::from(one[i]) + u16::from(two[i])) / 2) as u8);
            }
        }
        if look == 0 {
            canvas.fade(WHITE, 1.0 - (since / 128.0) as f32);
        } else {
            canvas.fade(BLACK, 1.0 - (since / 32.0) as f32);
        }
    }
}
