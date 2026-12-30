//! Falling columns, then bars that turn to the beat and leave three echoes,
//! then a picture that slides in and is switched off like an old television.
//! From TECHNO/KOE.C by Psi and PANIC/SHUTDOWN.C by Wildfire; picture by Pixel.

use super::{FRAMES, Kind, Look, Part, sine};
use crate::canvas::{BLACK, Canvas, Image, Picture, Rgb, WHITE, blend, vga};
use crate::glyphs::{Set, dither};
use crate::mosaic;
use crate::s3m::Score;
use crate::text::{self, Cell, Edges, Grid, Style, brightness};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Bars and troll: line characters for the bars, AAlib's way for the picture.",
    ),
    (
        Kind::Second,
        "Bars and troll: all of it in the four shades every terminal has.",
    ),
    (
        Kind::Mosaic,
        "Bars and troll: Mosaic, wedges on the edges of the bars.",
    ),
    (Kind::Blocks, "Bars and troll: blocks, the plain picture."),
];

/// Pictures of the three movements of the bars.
const FIRST: usize = 420;
const SECOND: usize = 840;
const THIRD: usize = 980;
/// The third is pushed aside when this many pictures of it are left.
const PUSH: usize = 333;
/// Echoes of the bars.
const LAYERS: usize = 4;
/// The bars reach this far from their middle, in halves of a bar.
const REACH: f32 = 21.0;
/// Pictures of the troll's shaking and of the wait after it.
const SHAKE: usize = 50;
const STAND: usize = 420;
/// Pictures of the line that is left, and of the dot.
const LINE: usize = 47;
const DOT: usize = 60;

/// Where the bars are in one picture.
#[derive(Clone, Copy)]
struct Bars {
    /// Direction of a bar and across it, and half of a bar's width.
    turn: [f32; 2],
    half: f32,
    middle: [f32; 2],
}

#[derive(Clone, Copy)]
enum Scene {
    /// White that falls away in four columns: how far each has fallen in
    /// lines, and how white the screen is.
    Columns([i32; 4], f32),
    /// Number of the picture, and the first one of its movement.
    Bars(usize, usize, i32),
    /// The picture's shift to the right and its light, and noise in it.
    Troll(f32, i32, f32),
    /// The picture pressed to this share of its height, and its light.
    Pressed(f32, f32),
    /// What is left of a line, as a share of the screen's width.
    Line(f32),
    Dot(f32),
    Black,
}

pub struct Bar {
    bars: Vec<Bars>,
    beats: Vec<f64>,
    /// Seconds from the start: the bars, the troll, and when it is put out.
    turning: f64,
    troll: f64,
    out: f64,
    shake: Vec<f32>,
    picture: Image,
    scene: Scene,
    /// The colours of no, one, two, three and four bars in one place.
    colours: [Rgb; LAYERS + 1],
    shades: Set,
    tones: Set,
    shapes: Set,
}

/// The pictures of all three movements, one step of the original for each.
fn movements() -> Vec<Bars> {
    let mut out = Vec::new();
    for (count, start, wide) in [
        (FIRST, 45, 50 * 64),
        (SECOND, 50, 100 * 64),
        (THIRD, 45, 100 * 64),
    ] {
        let first = count == FIRST;
        let (mut turn, mut faster) = (start, 10);
        // The first movement counts the width in hundredths, the others in
        // 64 times as many.
        let (mut wide, mut change) = if first { (wide / 64, 0) } else { (wide, 0) };
        let mut circle = 0;
        for _ in 0..count {
            let angle = turn as f32 / 512.0 * std::f32::consts::PI;
            let share = if first { wide } else { wide / 64 };
            let radius = if circle < 32 {
                circle as f32 / 8.0
            } else {
                0.25
            };
            let middle = if count == THIRD {
                [
                    160.0 + sine(circle) as f32 * radius,
                    100.0 + sine(circle + 256) as f32 * radius,
                ]
            } else {
                [160.0, 100.0]
            };
            out.push(Bars {
                turn: [angle.sin(), angle.cos()],
                half: 16.0 * share as f32 / 100.0,
                middle,
            });
            turn += if first { 2 } else { faster / 10 };
            circle += 17;
            faster += 1;
            wide += change;
            if wide < if first { 25 } else { 0 } {
                wide -= change;
                change = -change;
            }
            change -= 1;
        }
    }
    out
}

/// Pixels a picture has moved after `frame` pictures of the original's push.
fn push(frame: usize) -> i32 {
    let (mut place, mut speed) = (0, 0);
    for _ in 0..frame.min(200) {
        place += speed / 4;
        if place >= 320 {
            return 320;
        }
        speed += 1;
    }
    place
}

/// Pictures the push takes.
fn pushed() -> usize {
    (0..200)
        .find(|frame| push(*frame) == 320)
        .expect("it arrives")
}

impl Bar {
    /// `start`: when the part begins in the music.
    pub fn new(score: &Score, start: f64) -> Self {
        let mut shake = Vec::new();
        let (mut at, mut slower) = (0, 8);
        for _ in 0..SHAKE {
            slower = if slower > 1023 { 1024 } else { slower * 5 / 4 };
            shake.push((sine(at) / slower) as f32);
            at += slower + 100;
        }
        let troll = score.time_of(35, 49);
        let stands = troll + (pushed() + SHAKE) as f64 / FRAMES;
        let out = (stands + STAND as f64 / FRAMES).min(score.time_of(37, 64 - 5));
        Self {
            bars: movements(),
            beats: score.beats(start).map(|beat| beat - start).collect(),
            turning: score.time_of(26, 31) - start + 5.0 / FRAMES,
            troll: troll - start,
            out: out - start,
            shake,
            picture: Picture::load(include_bytes!("../../data/troll.pic")).rgb(),
            scene: Scene::Black,
            colours: colours(0),
            shades: Set::ramp(" ░▒▓█"),
            tones: Set::ramp(" .-:~;+=ixoawXm#8@"),
            shapes: Set::new("/\\|_-^()\"'`,.:;LJ7T"),
        }
    }

    fn scene(&self, time: f64) -> Scene {
        let frames = |from: f64| ((time - from) * FRAMES + 1e-6).max(0.0) as usize;
        if time < self.turning {
            let mut fallen = [0; 4];
            let mut white = 1.0;
            for (n, place) in fallen.iter_mut().enumerate() {
                // The first falls at once, the others after four pictures of
                // growing white.
                let beat = self.beats[n] + if n == 0 { 0.0 } else { 4.0 / FRAMES };
                if time >= beat {
                    let n = frames(beat) as i32 + 1;
                    *place = n * (n + 1) / 2;
                    white = 1.0 - (n - 1) as f32 / 8.0;
                }
            }
            for beat in &self.beats[1..5] {
                if time >= *beat && time < *beat + 4.0 / FRAMES {
                    white = [0.125, 0.25, 0.75, 1.0][frames(*beat).min(3)];
                } else if time >= *beat && *beat >= self.turning - 0.1 {
                    white = 1.0;
                }
            }
            return Scene::Columns(fallen, white.max(0.0));
        }
        let n = frames(self.turning);
        let pushes = FIRST + SECOND + THIRD - PUSH;
        if n < pushes + pushed() {
            let first = if n < FIRST + SECOND {
                0
            } else {
                FIRST + SECOND
            };
            return Scene::Bars(n, first, push(n.saturating_sub(pushes)));
        }
        if time < self.troll {
            return Scene::Black;
        }
        if time < self.out {
            let n = frames(self.troll);
            if n < pushed() {
                return Scene::Troll((320 - push(n)) as f32, 0, 1.0);
            }
            let n = n - pushed();
            let calm = (n as f32 / SHAKE as f32).min(1.0);
            return Scene::Troll(
                self.shake.get(n).map_or(0.0, |x| -x),
                (45 - 3 * n as i32).max(0),
                (1.0 - calm).powi(2),
            );
        }
        let mut n = frames(self.out);
        if n < 3 {
            return Scene::Pressed(0.5, 0.2);
        }
        n -= 3;
        let mut high = 32;
        while high > 2 {
            if n == 0 {
                return Scene::Pressed(high as f32 / 200.0, 1.0 - high as f32 / 64.0);
            }
            n -= 1;
            high = high * 5 / 6;
        }
        if n < LINE {
            return Scene::Line(1.0 - (20 + 3 * n) as f32 / 160.0);
        }
        n -= LINE;
        if n < DOT {
            let angle = n as f32 / 120.0 * 6.0 * std::f32::consts::PI;
            return Scene::Dot((angle.cos() * 31.0 + 32.0) / 63.0);
        }
        Scene::Black
    }

    /// How the beat lights the bars, 0 to 15.
    fn flash(&self, time: f64) -> i32 {
        let next = self.beats.partition_point(|beat| *beat <= time);
        match next.checked_sub(1) {
            Some(n) => (15 - ((time - self.beats[n]) * FRAMES) as i32).max(0),
            None => 0,
        }
    }

    /// The bars seen now, the newest first.
    fn layers(&self, n: usize, first: usize) -> impl Iterator<Item = Bars> + '_ {
        let delay = if first == 0 { 8 } else { 4 };
        (0..LAYERS)
            .filter_map(move |layer| n.checked_sub(layer * delay))
            .filter(move |n| *n >= first)
            .map(|n| self.bars[n])
    }

    /// The bars in line characters: each cell gets the direction of the newest
    /// bar in it and the light of all of them.
    fn line_cells(&self, n: usize, first: usize, shift: f32, canvas: &Canvas, grid: &mut Grid) {
        let layers: Vec<Bars> = self.layers(n, first).collect();
        let view = canvas.view(0.0, 200.0);
        let (wide, high) = canvas.cell();
        const ACROSS: usize = 3;
        const DOWN: usize = 4;
        let glyphs: Vec<char> = layers.iter().map(|bars| direction(bars.turn)).collect();
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let mut hits = [0usize; LAYERS];
                for i in 0..ACROSS * DOWN {
                    let dx = ((i % ACROSS) as f32 + 0.5) / ACROSS as f32;
                    let dy = ((i / ACROSS) as f32 + 0.5) / DOWN as f32;
                    let x = ((col as f32 + dx) * wide as f32 - view.x0) / view.sx - shift;
                    let y = ((row as f32 + dy) * high as f32 - view.y0) / view.sy;
                    for (hit, bars) in hits.iter_mut().zip(&layers) {
                        *hit += usize::from(bars.cover(x, y));
                    }
                }
                let full = (ACROSS * DOWN) as f32;
                let level = hits.iter().sum::<usize>() as f32 / full;
                // The newest bar that has half of the cell is on top.
                let top = hits.iter().position(|hit| hit * 2 >= ACROSS * DOWN);
                let colour = level_colour(&self.colours, level);
                let glyph = match top {
                    _ if level > 3.4 => '█',
                    Some(n) => glyphs[n],
                    None => ' ',
                };
                let cell = if grid.plain() {
                    Cell {
                        glyph,
                        ink: match level {
                            ..1.3 => text::DIM,
                            ..2.4 => text::NORMAL,
                            _ => text::BOLD,
                        },
                        paper: BLACK,
                    }
                } else {
                    let fill = [0.0, 0.22, 0.42, 0.66, 1.0];
                    let at = (level as usize).min(3);
                    let part = fill[at] + (fill[at + 1] - fill[at]) * (level - at as f32);
                    Cell {
                        glyph,
                        ink: blend(colour, WHITE, 0.18),
                        paper: blend(BLACK, colour, part),
                    }
                };
                grid.set(col, row, cell);
            }
        }
    }
}

impl Bars {
    fn cover(&self, x: f32, y: f32) -> bool {
        if self.half < 0.01 {
            return false;
        }
        // Lines are higher than columns are wide.
        let (x, y) = ((x - self.middle[0]) / 1.2, y - self.middle[1]);
        let across = (x * self.turn[1] - y * self.turn[0]) / self.half;
        across.abs() < REACH && (across + 1.0).rem_euclid(4.0) < 2.0
    }
}

/// The line character closest to a direction.
fn direction([x, y]: [f32; 2]) -> char {
    let steep = y.abs() / x.abs().max(1e-6);
    match steep {
        4.0.. => '│',
        0.7.. if (x < 0.0) == (y < 0.0) => '╲',
        0.7.. => '╱',
        _ => '─',
    }
}

/// The palette with the light of a beat, 0 to 15.
fn colours(flash: i32) -> [Rgb; LAYERS + 1] {
    [
        [0, 0, 0],
        [38, 33, 44],
        [52, 45, 58],
        [67, 61, 73],
        [83, 77, 89],
    ]
    .map(|rgb: [i32; 3]| {
        let lift = [flash, flash * 7 / 9, flash * 5 / 9];
        std::array::from_fn(|i| vga(rgb[i] * 64 / 111 * (10 + lift[i]) / 10))
    })
}

fn level_colour(colours: &[Rgb; LAYERS + 1], level: f32) -> Rgb {
    let at = (level as usize).min(LAYERS - 1);
    blend(colours[at], colours[at + 1], level - at as f32)
}

/// Noise that stands still: the same for a place in every picture.
fn noise(x: usize, y: usize) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    n = (n ^ n >> 15).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ n >> 12).wrapping_mul(0x297a_2d39);
    ((n ^ n >> 15) & 0xffff) as f32 / 65_535.0
}

/// Fills a box given in the original's coordinates.
fn fill(canvas: &mut Canvas, x: [f32; 2], y: [f32; 2], colour: Rgb) {
    let view = canvas.view(0.0, 200.0);
    let [left, top] = view.at(x[0], y[0]);
    let [right, bottom] = view.at(x[1], y[1]);
    let clip = |v: f32, most: usize| (v.round().max(0.0) as usize).min(most);
    let (from, to) = (clip(left, canvas.w), clip(right, canvas.w));
    for line in clip(top, canvas.h)..clip(bottom, canvas.h) {
        if from < to {
            canvas.px[line * canvas.w + from..line * canvas.w + to].fill(colour);
        }
    }
}

impl Part for Bar {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        self.scene = self.scene(time);
        let view = canvas.view(0.0, 200.0);
        match self.scene {
            Scene::Black => {}
            Scene::Columns(fallen, white) => {
                // The columns fill windows that are wider than the screen.
                let wide = canvas.w as f32 / view.sx / 4.0;
                let left = 160.0 - 2.0 * wide;
                for (n, fallen) in fallen.into_iter().enumerate() {
                    let x = left + wide * n as f32;
                    fill(
                        canvas,
                        [x, x + wide],
                        [fallen as f32, 260.0],
                        [45, 52, 60].map(vga),
                    );
                }
                canvas.fade(WHITE, white);
            }
            Scene::Bars(n, first, shift) => {
                self.colours = colours(self.flash(time));
                if canvas.kind == Kind::First {
                    return;
                }
                let layers: Vec<Bars> = self.layers(n, first).collect();
                for y in 0..canvas.h {
                    for x in 0..canvas.w {
                        let [u, v] = view.back(x, y);
                        let count = layers
                            .iter()
                            .filter(|bars| bars.cover(u - shift as f32, v))
                            .count();
                        canvas.px[y * canvas.w + x] = self.colours[count];
                    }
                }
            }
            Scene::Troll(shift, light, grain) => {
                let lift = light as f32 * 255.0 / 63.0;
                let grain = if canvas.letters() { grain } else { 0.0 };
                let (wide, high) = canvas.cell();
                let w = canvas.w;
                for y in 0..canvas.h {
                    for x in 0..w {
                        let [u, v] = view.back(x, y);
                        let u = u - shift;
                        // Black on both sides, as the picture has it.
                        if !(43.0..278.0).contains(&u) || !(0.0..200.0).contains(&v) {
                            canvas.px[y * w + x] = [lift as u8; 3];
                            continue;
                        }
                        let colour = self.picture.sample(u, v * 2.0);
                        let rough = grain * (noise(x / wide, y / high) - 0.45) * 170.0;
                        canvas.px[y * w + x] =
                            colour.map(|v| (f32::from(v) + lift + rough).clamp(0.0, 255.0) as u8);
                    }
                }
            }
            Scene::Pressed(share, white) => {
                for y in 0..canvas.h {
                    for x in 0..canvas.w {
                        let [u, v] = view.back(x, y);
                        let v = (v - 100.0) / share + 100.0;
                        if (43.0..278.0).contains(&u) && (0.0..200.0).contains(&v) {
                            canvas.px[y * canvas.w + x] =
                                blend(self.picture.sample(u, v * 2.0), WHITE, white);
                        }
                    }
                }
            }
            Scene::Line(part) => {
                let half = part * canvas.w as f32 / view.sx / 2.0;
                let high = canvas.cell().1 as f32 / view.sy / 4.0;
                fill(
                    canvas,
                    [160.0 - half, 160.0 + half],
                    [100.0 - high, 100.0 + high],
                    WHITE,
                );
            }
            Scene::Dot(light) => {
                let (wide, high) = canvas.cell();
                let (wide, high) = (wide as f32 / view.sx / 4.0, high as f32 / view.sy / 4.0);
                let light = [(light * 255.0) as u8; 3];
                fill(
                    canvas,
                    [160.0 - wide, 160.0 + wide],
                    [100.0 - high, 100.0 + high],
                    light,
                );
            }
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        grid.cells.fill(text::EMPTY);
        let middle = (grid.cols / 2, grid.rows / 2);
        match self.scene {
            Scene::Black => {}
            // The line and the dot are characters, in both looks.
            Scene::Line(part) => {
                let half = (part * middle.0 as f32).round() as usize;
                for col in middle.0.saturating_sub(half)..(middle.0 + half).min(grid.cols) {
                    grid.light(col, middle.1, '─', WHITE);
                }
            }
            Scene::Dot(light) => {
                let glyph = match light {
                    0.75.. => '*',
                    0.4.. => '+',
                    0.12.. => '·',
                    _ => ' ',
                };
                grid.light(middle.0, middle.1, glyph, [(light * 255.0) as u8; 3]);
            }
            _ if canvas.kind == Kind::Second => self.shade(canvas, grid),
            Scene::Bars(n, first, shift) => {
                self.line_cells(n, first, shift as f32, canvas, grid);
            }
            Scene::Columns(..) if grid.plain() => self.shade(canvas, grid),
            Scene::Columns(..) => mosaic::picture(grid, canvas),
            Scene::Troll(..) | Scene::Pressed(..) => {
                let style = Style {
                    tones: &self.tones,
                    edges: Edges::Forms(&self.shapes),
                    paper: [0.42, 1.0],
                    print: 0.95,
                    full: if grid.plain() { 0.62 } else { 0.7 },
                    dither: 0.6,
                    edge: 0.42,
                };
                if grid.plain() {
                    text::picture(grid, &text::stark(canvas), &style);
                } else {
                    text::picture(grid, canvas, &style);
                }
            }
        }
    }
}

impl Bar {
    /// The canvas in shades of the picture's own colours.
    fn shade(&self, canvas: &Canvas, grid: &mut Grid) {
        let window = text::Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let colour = window.mean(col, row);
                let most = colour.iter().copied().max().unwrap_or(0);
                let light = if grid.plain() {
                    brightness(colour) * 1.2
                } else {
                    f32::from(most) / 255.0
                };
                let old = grid.old(col, row).glyph;
                let glyph = self.shades.tone(light, dither(col, row) * 0.6, old);
                let (mut ink, mut paper) = (text::NORMAL, BLACK);
                if !grid.plain() {
                    // Paper of the same colour takes the check out of the
                    // dither; the ink adds what is missing.
                    paper = blend(BLACK, colour, 0.55);
                    let share = glyph.weight.max(0.2);
                    ink = std::array::from_fn(|i| {
                        let rest = f32::from(colour[i]) - f32::from(paper[i]) * (1.0 - share);
                        (rest / share).min(255.0) as u8
                    });
                }
                let glyph = glyph.char;
                grid.set(col, row, Cell { glyph, ink, paper });
            }
        }
    }
}
