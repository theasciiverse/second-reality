//! The title closes, a floor drops in, and two glass bodies bounce and turn.
//! From GLENZ/MAIN.C, ZOOMER.C and VEC.ASM by Psi; floor by Pixel.

use super::blast::{FORMS, TONES, draw_picture, print_style, title};
use super::{FRAMES, Kind, Look, Part, sine};
use crate::canvas::{BLACK, Canvas, Image, Picture, Rgb, blend, vga};
use crate::glyphs::{Set, dither};
use crate::s3m::Score;
use crate::text::{self, Cell, Edges, Grid, Window, brightness};

/// Ticks of the music until the first body falls.
const FALL: f64 = 333.0;
const GREY: Rgb = [121; 3];

/// Cube corners and the tips of a pyramid on each side.
fn body(corner: f32, tip: f32) -> [[f32; 3]; 14] {
    let (c, t) = (corner, tip);
    [
        [-c, -c, -c],
        [c, -c, -c],
        [c, c, -c],
        [-c, c, -c],
        [-c, -c, c],
        [c, -c, c],
        [c, c, c],
        [-c, c, c],
        [0.0, 0.0, -t],
        [0.0, 0.0, t],
        [t, 0.0, 0.0],
        [-t, 0.0, 0.0],
        [0.0, t, 0.0],
        [0.0, -t, 0.0],
    ]
}

const FACES: [[usize; 3]; 24] = [
    [0, 1, 8],
    [1, 2, 8],
    [2, 3, 8],
    [3, 0, 8],
    [2, 1, 10],
    [1, 5, 10],
    [5, 6, 10],
    [6, 2, 10],
    [2, 6, 12],
    [6, 7, 12],
    [7, 3, 12],
    [3, 2, 12],
    [0, 3, 11],
    [3, 7, 11],
    [7, 4, 11],
    [4, 0, 11],
    [5, 1, 13],
    [1, 0, 13],
    [0, 4, 13],
    [4, 5, 13],
    [5, 4, 9],
    [4, 7, 9],
    [7, 6, 9],
    [6, 5, 9],
];

/// What moves, picture by picture.
#[derive(Clone)]
struct State {
    frame: i32,
    turn: [i32; 2],
    height: i32,
    speed: i32,
    bounce: (i32, i32),
    wobble: i32,
    wobbling: i32,
    /// Size of the first body across, down and deep, and of the second.
    size: [i32; 3],
    second: i32,
    /// Where the bodies float.
    first_at: [i32; 3],
    second_at: [i32; 3],
    bright: bool,
}

impl State {
    fn new() -> Self {
        Self {
            frame: 0,
            turn: [0; 2],
            height: -9000,
            speed: 0,
            bounce: (6, 7),
            wobble: 0,
            wobbling: 0,
            size: [120; 3],
            second: 0,
            first_at: [0; 3],
            second_at: [0; 3],
            bright: false,
        }
    }

    fn step(&mut self) {
        self.frame += 1;
        let frame = self.frame;
        self.turn[0] += 32;
        self.turn[1] += 7;
        if frame > 900 {
            let a = frame - 900;
            let b = a.min(50);
            self.first_at = [
                sine(a * 3) * b / 10,
                sine(a * 5) * b / 10,
                (sine(a * 4) / 2 + 128) * b / 16,
            ];
            let swing = [-sine(a * 6), -sine(a * 7), sine(a * 8) + 128];
            self.second_at = if frame > 1800 {
                let far = (frame - 1800 + 64).min(1024);
                let a = far;
                [-sine(a * 6), -sine(a * 7), sine(a * 8) + 128].map(|v| v * far / 40)
            } else {
                swing
            };
            let late = (1800 - frame).max(-99);
            if late < 0 {
                self.first_at[1] -= late * late / 2;
            }
        }
        if frame > 800 {
            if frame > 2009 {
                for size in self.size.iter_mut().chain([&mut self.second]) {
                    *size = (*size - 1).max(0);
                }
            } else {
                self.second = (self.second + 2).min(180);
            }
            self.bright |= self.second > self.size[0];
            return;
        }
        if frame < 710 {
            self.speed += 31;
            self.height += self.speed / 40;
            if self.height > -300 {
                self.height -= self.speed / 40;
                self.speed = -self.speed * self.bounce.0 / self.bounce.1;
                self.bounce.0 += 2;
                self.bounce.1 += 1;
            }
            if self.height > -900 && self.speed > 0 {
                self.wobble = (self.height + 900) * 5 / 3;
                self.wobbling = 0;
            }
        } else if self.height > -2800 {
            self.height -= 16;
        } else if self.height < -2800 {
            self.height += 16;
        }
        self.size = [
            120 + self.wobble / 30,
            120 + self.wobble / 30,
            120 - self.wobble / 30,
        ];
        let before = self.wobble;
        self.wobble += self.wobbling;
        if (before < 0 && self.wobble > 0) || (before > 0 && self.wobble < 0) {
            self.wobbling = self.wobbling * 5 / 6;
        }
        self.wobbling -= self.wobble / 20;
    }
}

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Glass bodies: letters in front, and what is behind shines on their paper.",
    ),
    (
        Kind::Second,
        "Glass bodies: only edges, in Braille, the finest line a terminal has.",
    ),
    (
        Kind::Mosaic,
        "Glass bodies: Mosaic, blocks and wedges that follow every slope.",
    ),
    (
        Kind::Blocks,
        "Glass bodies: blocks, the picture of the first version.",
    ),
];
/// Letters for the panes: the more light on one, the heavier.
const PANES: &str = ".:;+=xoO0X#8";

pub struct Glenz {
    tones: Set,
    forms: Set,
    panes: Set,
    /// Whether the canvas shows the bodies, and the colours of what is in
    /// front and behind.
    floating: bool,
    /// Whether it shows the floor coming down.
    falling: bool,
    fronts: Vec<Rgb>,
    behind: [Rgb; 16],
    title: Image,
    /// The title once its light colours turned grey.
    dimmed: Image,
    floor: Picture,
    state: State,
    fall: f64,
    /// Line where the title is cut, from above, and the floor's place, for
    /// every picture until they rest.
    closing: Vec<i32>,
    drop: Vec<i32>,
    glass: Vec<u8>,
    face: Vec<u8>,
}

impl Glenz {
    /// `begin`: the part's start in the music.
    pub fn new(score: &Score, begin: f64) -> Self {
        let title = title();
        let plain = title.rgb();
        let dimmed = Image {
            px: title
                .px
                .iter()
                .zip(&plain.px)
                .map(|(i, rgb)| if *i < 128 { GREY } else { *rgb })
                .collect(),
            ..plain
        };
        let (mut closing, mut line, mut speed) = (vec![0], 0, 0);
        while line < 260 {
            speed += 1;
            line = (line + speed / 4).min(260);
            closing.push(line);
        }
        let (mut drop, mut place, mut speed) = (Vec::new(), 0, 0i32);
        loop {
            speed += 1;
            place += speed;
            if place > 48 * 16 {
                place -= speed;
                speed = -speed * 2 / 3;
                if speed.abs() < 4 {
                    break;
                }
            }
            drop.push(place / 16);
        }
        Self {
            tones: Set::ramp(TONES),
            forms: Set::new(FORMS),
            panes: Set::ramp(PANES),
            floating: false,
            falling: false,
            fronts: Vec::new(),
            behind: [BLACK; 16],
            title: title.rgb(),
            dimmed,
            floor: Picture::load(include_bytes!("../../data/floor.pic")),
            state: State::new(),
            fall: score.after_ticks(begin, FALL) - begin,
            closing,
            drop,
            glass: Vec::new(),
            face: Vec::new(),
        }
    }

    /// Colour (0 to 15) of the floor at a place on the screen.
    fn floor_at(&self, x: f32, y: f32, place: i32) -> u8 {
        let top = (130 + place / 2) as f32;
        let edge = (130 + place * 3 / 2) as f32;
        let row = if y < top {
            return 0;
        } else if y < edge {
            ((y - top) * 100.0 / (edge - top)) as usize
        } else {
            100 + (y - edge) as usize
        };
        if (0.0..320.0).contains(&x) && row < 108 {
            self.floor.px[row * 320 + x as usize]
        } else {
            0
        }
    }

    /// The colours behind the glass.
    fn back(&self, frame: i32) -> [[i32; 3]; 16] {
        std::array::from_fn(|i| {
            if frame <= 785 {
                return self.floor.palette[i].map(i32::from);
            }
            let bit = |n: usize, value: i32| if i & n != 0 { value } else { 0 };
            let grey = bit(8, 16);
            [bit(1, 10) + bit(2, 30) + bit(4, 20) + grey, grey, grey]
        })
    }

    /// The first body's front is ink, everything behind it paper. Where that
    /// body is not, the second one's front is ink on its own back.
    fn pane(&self, grid: &Grid, window: &Window, col: usize, row: usize, canvas: &Canvas) -> Cell {
        let (mut paper, mut ink) = ([0u32; 3], [0u32; 3]);
        let (mut count, mut inked) = (0, 0);
        window.pixels(col, row, |_, at| {
            let mark = canvas.marks[at];
            let (face, behind) = (usize::from(mark >> 8), usize::from(mark & 15));
            let (front, back) = match face {
                0 if behind & 1 == 1 && canvas.kind == Kind::First => {
                    (Some(self.behind[behind]), self.behind[behind & !1])
                }
                0 => (None, self.behind[behind]),
                face => (Some(self.fronts[face]), self.behind[behind]),
            };
            count += 1;
            for i in 0..3 {
                paper[i] += u32::from(back[i]);
            }
            if let Some(front) = front {
                inked += 1;
                for i in 0..3 {
                    ink[i] += u32::from(front[i]);
                }
            }
        });
        let paper = paper.map(|v| (v / count * 9 / 10) as u8);
        // A letter covers little, so the pane tints the paper too, or a clear
        // body would vanish before a red one.
        let tint = if canvas.kind == Kind::First {
            0.55
        } else {
            0.0
        };
        let paper = blend(paper, window.mean(col, row), tint);
        let clear = Cell {
            glyph: ' ',
            ink: BLACK,
            paper: if grid.plain() { BLACK } else { paper },
        };
        if inked * 2 < count || canvas.kind == Kind::Second {
            return clear;
        }
        let ink = ink.map(|v| (v / inked) as u8);
        let old = grid.old(col, row).glyph;
        let glyph = self
            .panes
            .tone(brightness(ink) * 1.3, dither(col, row) * 0.2, old)
            .char;
        // Glass keeps its colour in the light: only the letters get heavier.
        let most = ink.iter().copied().max().unwrap_or(1).max(1);
        let gain = (f32::from(most) * 0.4 + 153.0) / f32::from(most);
        let ink = ink.map(|v| (f32::from(v) * gain).min(255.0) as u8);
        Cell {
            glyph,
            ink: if grid.plain() {
                text::strength(ink)
            } else {
                ink
            },
            paper: clear.paper,
        }
    }

    fn draw_bodies(&mut self, canvas: &mut Canvas) {
        let state = self.state.clone();
        let frame = state.frame;
        let view = canvas.view(0.0, 200.0);
        self.glass.clear();
        self.glass.resize(canvas.px.len(), 0);
        self.face.clear();
        self.face.resize(canvas.px.len(), 0);
        let back = self.back(frame);
        let mut colours = [[0; 3]; 25];
        let bodies = [
            (body(5000.0, 8500.0), state.turn, state.size, state.first_at),
            (
                body(5940.0, 10395.0),
                state.turn.map(|a| 3600 - a / 3),
                [state.second; 3],
                state.second_at,
            ),
        ];
        let mut outline = Vec::new();
        for (which, (points, turn, size, at)) in bodies.into_iter().enumerate() {
            if size[0] <= 4 || (which == 1 && frame <= 800) {
                continue;
            }
            let flat = points.map(|p| {
                let [x, y, z] = rotate(p, turn);
                let scale = size.map(|s| s as f32 * 64.0 / 32768.0);
                let x = x * scale[0] + at[0] as f32;
                let mut y = y * scale[2] + (state.height + 1500 + at[1]) as f32;
                let z = z * scale[1] + (7500 + at[2]) as f32;
                if frame < 800 {
                    y = y.min(1500.0);
                }
                [256.0 * x / z + 160.0, 213.0 * y / z + 130.0]
            });
            for (i, face) in FACES.iter().enumerate() {
                let [a, b, c] = face.map(|p| flat[p]);
                let area = (a[0] - b[0]) * (a[1] - c[1]) - (a[1] - b[1]) * (a[0] - c[0]);
                let front = area >= 0.0;
                // Every other face is blue in the first body, clear in the second.
                let odd = i % 2 == 0;
                let corners = [a, b, c].map(|p| view.at(p[0], p[1]));
                let wide = canvas.w;
                outline.push((which, front, corners));
                if which == 0 && front {
                    let light = if state.bright {
                        (area / 256.0) as i32 + (area / 512.0) as i32
                    } else {
                        (area / 128.0) as i32
                    }
                    .clamp(0, 63);
                    colours[i + 1] = if odd {
                        [7, light / 2, light]
                    } else {
                        [light; 3]
                    };
                    let face = &mut self.face;
                    canvas.scan(&corners, |line, from, to| {
                        face[line * wide + from..line * wide + to].fill(i as u8 + 1);
                    });
                    continue;
                }
                let bits = match (which, front, odd) {
                    (0, _, true) => 4,
                    (0, ..) => 0,
                    (_, true, true) => 0,
                    (_, true, false) => 1,
                    (_, false, true) => 4,
                    (_, false, false) => 2,
                };
                let glass = &mut self.glass;
                canvas.scan(&corners, |line, from, to| {
                    for value in &mut glass[line * wide + from..line * wide + to] {
                        *value ^= bits;
                    }
                });
            }
        }
        // The floor fades before the bodies rise, everything at the end.
        let fade = match frame {
            2070.. => (2133 - frame).max(0),
            701..765 => 764 - frame,
            _ => 64,
        };
        let plain = back.map(|rgb| rgb.map(|v| vga(v * fade / 64)));
        let mixed: Vec<[Rgb; 16]> = colours
            .iter()
            .map(|front| back.map(|rgb| std::array::from_fn(|i| vga(front[i] + rgb[i] / 4))))
            .collect();
        self.floating = true;
        self.behind = plain;
        self.fronts = colours.iter().map(|rgb| rgb.map(vga)).collect();
        if canvas.letters() {
            // Edges behind first: the last line drawn lies on top.
            let depth = |which: usize, front: bool| match (which, front) {
                (1, false) => 0,
                (0, false) => 1,
                (1, true) => 2,
                _ => 3,
            };
            outline.sort_by_key(|(which, front, _)| depth(*which, *front));
            let fade = fade as f32 / 64.0;
            let numbers = [
                [110, 30, 30],
                [70, 90, 140],
                [255, 120, 90],
                [215, 230, 255],
            ]
            .map(|rgb| canvas.line_colour(blend(BLACK, rgb, fade)));
            for (which, front, c) in outline {
                if !front && canvas.kind == Kind::First {
                    continue;
                }
                for i in 0..3 {
                    canvas.line(c[i], c[(i + 1) % 3], numbers[depth(which, front)]);
                }
            }
        }
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let at = y * canvas.w + x;
                let floor = if frame < 765 {
                    let [u, v] = view.back(x, y);
                    self.floor_at(u, v, 48)
                } else {
                    0
                };
                let behind = usize::from((self.glass[at] | floor) & 15);
                canvas.marks[at] = u16::from(self.face[at]) << 8 | behind as u16;
                canvas.px[at] = match self.face[at] {
                    0 => plain[behind],
                    face => mixed[usize::from(face)][behind],
                };
            }
        }
    }
}

/// Turns a point by the two angles (3600 is a full turn). The result is
/// across, down and deep.
fn rotate(p: [f32; 3], turn: [i32; 2]) -> [f32; 3] {
    let angle = |a: i32| ((a % 3600) as f32 / 1800.0 * std::f32::consts::PI).sin_cos();
    let ((sy, cy), (sx, cx)) = (angle(turn[0]), angle(turn[1]));
    [
        cy * p[0] + sx * sy * p[1] - cx * sy * p[2],
        cx * p[1] + sx * p[2],
        sy * p[0] - sx * cy * p[1] + cx * cy * p[2],
    ]
}

impl Part for Glenz {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        self.floating = false;
        self.falling = false;
        let picture = (time * FRAMES) as usize;
        let view = canvas.view(0.0, 200.0);
        if let Some(line) = self.closing.get(picture) {
            draw_picture(&self.title, canvas);
            let part = picture.min(32) as f32 / 32.0;
            let title = canvas.px.clone();
            draw_picture(&self.dimmed, canvas);
            for (to, from) in canvas.px.iter_mut().zip(title) {
                *to = blend(from, *to, part);
            }
            let (from, to) = (*line as f32 / 2.0, (400 - 125 * line / 260) as f32 / 2.0);
            for y in 0..canvas.h {
                let [_, v] = view.back(0, y);
                if v < from || v > to {
                    canvas.px[y * canvas.w..(y + 1) * canvas.w].fill(BLACK);
                }
            }
            return;
        }
        if time < self.fall {
            self.falling = true;
            let step = (picture - self.closing.len()).min(self.drop.len() - 1);
            let place = self.drop[step];
            for y in 0..canvas.h {
                for x in 0..canvas.w {
                    let [u, v] = view.back(x, y);
                    canvas.px[y * canvas.w + x] = self.floor.colour(self.floor_at(u, v, place));
                }
            }
            return;
        }
        let wanted = ((time - self.fall) * FRAMES) as i32 + 1;
        if wanted < self.state.frame {
            self.state = State::new();
        }
        while self.state.frame < wanted {
            self.state.step();
        }
        self.draw_bodies(canvas);
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        if !self.floating {
            let mut style = print_style(&self.tones, &self.forms);
            if self.falling {
                (style.edges, style.print, style.full) = (Edges::Tones, 2.0, 0.5);
                (style.tones, style.paper) = (&self.panes, [0.8, 1.0]);
            }
            text::picture(grid, canvas, &style);
            return;
        }
        let window = Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let cell = self.pane(grid, &window, col, row, canvas);
                grid.set(col, row, cell);
            }
        }
        text::dotted_lines(grid, canvas);
    }
}
