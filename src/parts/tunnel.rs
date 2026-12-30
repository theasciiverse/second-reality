//! The tunnel of dots. From TUNNELI/TUN10.PAS by Trug.

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Rgb};
use crate::cells;
use crate::text::{self, Cell, EMPTY, Grid};

const LOOKS: [Look; 2] = [
    (
        Kind::First,
        "Dot tunnel: Braille, because it is about dots and Braille is made of dots.",
    ),
    (
        Kind::Second,
        "Dot tunnel: a character for every dot, small far away and large up close.",
    ),
];

/// Pictures until the part ends.
pub const LENGTH: usize = 1060;
const RINGS: usize = 100;
const DOTS: usize = 64;

#[derive(Clone, Copy, Default)]
struct Ring {
    x: i32,
    y: i32,
    shade: i32,
}

pub struct Tunnel {
    /// The dots on screen, far ones first: place in Braille dots, depth, grey.
    dots: Vec<(usize, usize, usize, Rgb)>,
    rings: Vec<Ring>,
    done: usize,
    circles: Vec<[i16; 2]>,
    path: Vec<i16>,
}

fn words(d: &[u8]) -> Vec<i16> {
    d.as_chunks::<2>()
        .0
        .iter()
        .map(|w| i16::from_le_bytes(*w))
        .collect()
}

impl Tunnel {
    pub fn new() -> Self {
        let circles = words(include_bytes!("../../data/tunnel.dat"));
        Self {
            dots: Vec::new(),
            rings: vec![Ring::default(); RINGS + 1],
            done: 0,
            circles: circles.as_chunks::<2>().0.to_vec(),
            path: words(include_bytes!("../../data/path.dat")),
        }
    }

    fn step(&mut self) {
        let n = self.done;
        let sin = |i: usize| i32::from(self.path[i & 4095]);
        let cos = |i: usize| i32::from(self.path[4097 + (i & 2047)]);
        self.rings[RINGS].x = cos(n) - sin(n * 3) - cos(n);
        self.rings[RINGS].y = sin(n * 2) - cos(n) + sin(0);
        self.rings.copy_within(1.., 0);
        self.rings[RINGS - 1].shade = if n + 102 >= LENGTH {
            0
        } else if (n + 1) & 15 > 7 {
            128
        } else {
            64
        };
        self.done += 1;
    }
}

/// The original's greys, a little lighter because a dot is smaller than a
/// pixel of its time.
fn grey(shade: i32) -> Rgb {
    let level = match shade {
        68 | 132 => 0,
        128.. => (192 - shade) * 3 / 4,
        _ => 128 - shade,
    };
    [((level.clamp(0, 63) as f32 / 63.0).powf(0.7) * 255.0) as u8; 3]
}

impl Part for Tunnel {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        let wanted = ((time * FRAMES) as usize).min(LENGTH);
        if wanted < self.done {
            self.rings.fill(Ring::default());
            self.done = 0;
        }
        while self.done < wanted {
            self.step();
        }
        canvas.clear(BLACK);
        canvas.dots = true;
        self.dots.clear();
        let (wide, high) = (canvas.cols * 2, canvas.rows * 4);
        let scale = (high as f32 / 240.0).min(wide as f32 / 320.0);
        for depth in (4..=80).rev() {
            let ring = self.rings[depth];
            let shade = ring.shade + (depth as f32 / 1.3).round() as i32;
            if shade < 64 {
                continue;
            }
            let colour = grey(shade);
            let size = 16384 / (depth * 7 + 95);
            let (dx, dy) = (ring.x - self.rings[5].x, ring.y - self.rings[5].y);
            for [x, y] in &self.circles[size * DOTS..(size + 1) * DOTS] {
                let x = (i32::from(*x) + dx - 160) as f32 * scale + wide as f32 / 2.0;
                let y = (i32::from(*y) + dy - 100) as f32 * scale * 1.2 + high as f32 / 2.0;
                if x >= 0.0 && y >= 0.0 && (x as usize) < wide && (y as usize) < high {
                    canvas.px[y as usize * wide + x as usize] = colour;
                    self.dots.push((x as usize, y as usize, depth, colour));
                }
            }
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        if canvas.kind == Kind::First {
            cells::blocks(canvas, grid);
            return;
        }
        grid.cells.fill(EMPTY);
        for (x, y, depth, colour) in &self.dots {
            let glyph = match depth {
                ..8 => 'O',
                8..16 => 'o',
                16..26 => '*',
                26..40 => ':',
                _ => ['\'', '·', '·', '.'][y % 4],
            };
            let ink = if grid.plain() {
                text::strength(*colour)
            } else {
                *colour
            };
            let paper = BLACK;
            grid.set(x / 2, y / 4, Cell { glyph, ink, paper });
        }
    }
}
