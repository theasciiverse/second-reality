//! The cube covered in plasma. From PLZPART/VECT.C, PLZFILL.C and SPLINE.ASM
//! by Wildfire.

use std::f64::consts::TAU;

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Rgb, vga};
use crate::glyphs::Set;
use crate::text::{self, Edges, Grid, Style, Window};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Plasma cube: an alphabet for every side, so you can tell them apart.",
    ),
    (
        Kind::Second,
        "Plasma cube: the four shades every terminal has, one grain for all sides.",
    ),
    (
        Kind::Mosaic,
        "Plasma cube: Mosaic, blocks and wedges that follow every slope.",
    ),
    (
        Kind::Blocks,
        "Plasma cube: blocks, the picture of the first version.",
    ),
];
/// The alphabets of the sides: digits, signs, small letters, brackets, lines
/// and capitals.
const ALPHABETS: [&str; 6] = [
    "1723546980",
    " ·-~+=*%#&",
    "rcvsuoeahdmg",
    " '!/\\()[]{}$@",
    " ·─│┌┴├┼╬",
    "LTJCFSZAEUHDRNMB",
];

const CORNERS: [[f32; 3]; 8] = [
    [125.0, 125.0, 125.0],
    [125.0, -125.0, 125.0],
    [-125.0, -125.0, 125.0],
    [-125.0, 125.0, 125.0],
    [125.0, 125.0, -125.0],
    [125.0, -125.0, -125.0],
    [-125.0, -125.0, -125.0],
    [-125.0, 125.0, -125.0],
];
/// Corners of each side and its colours.
const SIDES: [([usize; 4], usize); 6] = [
    ([1, 2, 3, 0], 0),
    ([7, 6, 5, 4], 0),
    ([0, 4, 5, 1], 1),
    ([1, 5, 6, 2], 2),
    ([2, 6, 7, 3], 1),
    ([3, 7, 4, 0], 2),
];
/// The part of the texture on every side.
const TEXTURE: [[f32; 2]; 4] = [[64.0, 4.0], [190.0, 4.0], [190.0, 60.0], [64.0, 60.0]];

/// Path of the cube, one point every 64 pictures: x, y, distance, three
/// angles (1024 is a full turn) and two angles of the light.
const PATH: [[i16; 8]; 36] = {
    const fn p(y: i16, distance: i16, x: i16, yy: i16, z: i16, l: i16, m: i16) -> [i16; 8] {
        [0, y, distance, x * 100, yy * 100, z * 100, l, m]
    }
    [
        p(2000, 500, 0, 4, 6, 0, 0),
        p(2000, 500, 1, 5, 7, 0, 0),
        p(2000, 500, 2, 6, 8, 0, 0),
        p(2000, 500, 3, 7, 7, 0, 0),
        p(2000, 500, 4, 8, 6, 0, 0),
        p(-150, 500, 5, 7, 5, 0, 0),
        p(0, 500, 6, 6, 4, 0, 0),
        p(0, 500, 7, 5, 3, 0, 0),
        p(0, 500, 8, 4, 2, 32, 0),
        p(0, 500, 7, 3, 1, 64, 0),
        p(0, 500, 6, 2, 0, 96, 0),
        p(0, 450, 5, 1, 1, 128, 0),
        p(0, 400, 4, 0, 2, 160, 0),
        p(0, 350, 3, 1, 3, 192, 0),
        p(0, 300, 2, 2, 4, 224, 0),
        p(0, 300, 1, 3, 5, 256, 0),
        p(0, 300, 0, 4, 6, 256, 0),
        p(0, 300, 1, 5, 7, 256, 0),
        p(0, 300, 2, 6, 8, 256, 0),
        p(0, 300, 3, 7, 7, 256, 0),
        p(0, 300, 4, 8, 6, 256, 0),
        p(0, 300, 5, 7, 5, 256, 0),
        p(0, 300, 6, 6, 4, 256, 0),
        p(0, 300, 7, 5, 3, 256, 0),
        p(0, 300, 8, 4, 2, 256, 0),
        p(0, 300, 7, 3, 1, 256, 0),
        p(0, 300, 6, 2, 0, 256, 0),
        p(0, 300, 5, 1, 1, 256, 0),
        p(0, 300, 4, 0, 2, 256, 0),
        p(0, 300, 3, 1, 3, 256, 0),
        p(0, 300, 2, 2, 4, 256, 0),
        p(0, 300, 1, 3, 5, 256, 0),
        p(0, 350, 0, 4, 4, 0, 128),
        p(0, 400, 1, 3, 3, 64, 256),
        p(0, 450, 2, 2, 2, 128, 384),
        p(0, 500, 1, 1, 1, 192, 512),
    ]
};
const REST: [i16; 8] = [0, 0, 500, 0, 0, 0, 256, 512];

pub struct Cube {
    alphabets: [Set; 6],
    shades: Set,
    strokes: Set,
    weights: Vec<f32>,
    wave: Vec<f32>,
    colours: [Vec<[f32; 3]>; 3],
}

impl Cube {
    pub fn new() -> Self {
        let weights = include_bytes!("../../data/spline.dat")
            .as_chunks::<2>()
            .0
            .iter()
            .map(|w| f32::from(i16::from_le_bytes(*w)) / 32768.0)
            .collect();
        let ramp = |low: fn(i32) -> [i32; 3], high: fn(i32) -> [i32; 3]| {
            (0..64)
                .map(|a| if a < 32 { low(a) } else { high(a - 32) }.map(|v| v as f32))
                .collect()
        };
        Self {
            alphabets: ALPHABETS.map(Set::ramp),
            shades: Set::ramp(" ░▒▓█"),
            strokes: Set::new("/\\|-_"),
            weights,
            wave: (0..1536)
                .map(|a| ((f64::from(a) / 1024.0 * 2.0 * TAU).sin() * 127.0).trunc() as f32)
                .collect(),
            colours: [
                ramp(|a| [0, 0, a * 2], |a| [a * 2, a * 2, 63]),
                ramp(|a| [a * 2, 0, 0], |a| [63, a * 2, 0]),
                ramp(|a| [a, 0, a * 2 / 3], |a| [31 - a, a * 2, 21]),
            ],
        }
    }

    fn path(&self, picture: f64) -> [f32; 8] {
        let place = 4.0 * 256.0 + picture * 4.0;
        let (point, part) = (place as usize >> 8, place as usize & 255);
        let at = |i: usize| PATH.get(point + i).unwrap_or(&REST);
        std::array::from_fn(|i| {
            (0..4)
                .map(|k| f32::from(at(3 - k)[i]) * self.weights[part + k * 256])
                .sum()
        })
    }

    /// The texture's value (0 to 63) at a place, bent by a moving wave.
    fn texture(&self, u: f32, v: f32, shift: usize) -> usize {
        let bend = self.wave[((v as usize + shift) * 8) % 1024] / 3.0;
        let x = (u + bend).clamp(0.0, 255.0);
        let row = (v * 4.0 + self.wave[(x * 2.0) as usize]) as i32 & 511;
        ((self.wave[row as usize] / 4.0) as i32 + 32).clamp(0, 63) as usize
    }
}

fn turn(angle: f32) -> (f32, f32) {
    (angle / 1024.0 * std::f32::consts::TAU).sin_cos()
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Part for Cube {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let picture = time * FRAMES;
        let [tx, ty, distance, ax, ay, az, lx, ly] = self.path(picture);
        let ((sx, cx), (sy, cy), (sz, cz)) = (turn(ax), turn(ay), turn(az));
        let ((sl, cl), (sm, cm)) = (turn(lx), turn(ly));
        let light = [sl * sm * 127.0, cl * 127.0, sl * cm * 127.0];
        let turn = [
            [cy * cz, cy * sz, -sy],
            [sx * cz * sy - cx * sz, sx * sy * sz + cx * cz, cy * sx],
            [cx * cz * sy + sx * sz, cx * sy * sz - sx * cz, cy * cx],
        ];
        let corners = CORNERS.map(|c| {
            [
                dot(turn[0], c) + tx,
                dot(turn[1], c) + ty,
                dot(turn[2], c) + distance,
            ]
        });
        let view = canvas.view(0.0, 200.0);
        let shift = (picture as usize + 1) & 63;
        let wide = canvas.w;
        let mut px = std::mem::take(&mut canvas.px);
        let mut marks = std::mem::take(&mut canvas.marks);
        let mut outline = Vec::new();
        for (number, (side, colours)) in SIDES.into_iter().enumerate() {
            let [a, b, c, _] = side.map(|i| corners[i]);
            let edge = |to: [f32; 3]| std::array::from_fn(|i| to[i] - a[i]);
            let normal = cross(edge(b), edge(c));
            if dot(a.map(|v| -v), normal) > 0.0 {
                continue;
            }
            let bright = (dot(light, normal) / 250_000.0 + 32.0).clamp(0.0, 64.0) / 64.0;
            let table: Vec<Rgb> = self.colours[colours]
                .iter()
                .map(|rgb| rgb.map(|v| vga((v * bright) as i32)))
                .collect();
            let flat = side.map(|i| {
                let [x, y, z] = corners[i];
                view.at(
                    x * 256.0 / z + 160.0,
                    (y * 142.0 / z + 66.0) * 200.0 / 134.0,
                )
            });
            outline.push(flat);
            canvas.scan(&flat, |line, from, to| {
                marks[line * wide + from..line * wide + to].fill(number as u16 + 1);
                let y = line as f32 + 0.5;
                // The texture runs evenly along the edges and across the line.
                let mut ends = [(f32::MAX, [0.0; 2]), (f32::MIN, [0.0; 2])];
                for i in 0..4 {
                    let (p, q) = (flat[i], flat[(i + 1) % 4]);
                    if (p[1] <= y) == (q[1] <= y) {
                        continue;
                    }
                    let part = (y - p[1]) / (q[1] - p[1]);
                    let x = p[0] + (q[0] - p[0]) * part;
                    let (s, t) = (TEXTURE[i], TEXTURE[(i + 1) % 4]);
                    let place = std::array::from_fn(|k| s[k] + (t[k] - s[k]) * part);
                    if x < ends[0].0 {
                        ends[0] = (x, place);
                    }
                    if x > ends[1].0 {
                        ends[1] = (x, place);
                    }
                }
                let [(left, s), (right, t)] = ends;
                for x in from..to {
                    let part = (x as f32 + 0.5 - left) / (right - left).max(0.001);
                    let u = s[0] + (t[0] - s[0]) * part;
                    let v = s[1] + (t[1] - s[1]) * part;
                    px[line * wide + x] = table[self.texture(u, v, shift)];
                }
            });
        }
        canvas.px = px;
        canvas.marks = marks;
        if canvas.letters() {
            let colour = canvas.line_colour([235, 235, 245]);
            for flat in outline {
                for i in 0..4 {
                    canvas.line(flat[i], flat[(i + 1) % 4], colour);
                }
            }
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        let window = Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let (part, side) = window.mark(col, row);
                if part < 0.4 {
                    grid.set(col, row, text::EMPTY);
                    continue;
                }
                let tones = match canvas.kind {
                    Kind::First => &self.alphabets[usize::from(side) - 1],
                    _ => &self.shades,
                };
                let style = Style {
                    tones,
                    edges: Edges::Tones,
                    paper: [0.35, 0.6],
                    print: 2.0,
                    full: 0.8,
                    dither: 0.8,
                    edge: 1.0,
                };
                text::picture_cell(grid, &window, col, row, &style);
            }
        }
        text::lines(grid, canvas, &self.strokes);
    }
}
