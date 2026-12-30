//! Two sets of rings that cross. From TECHNO/KOEB.ASM and KOEA.ASM by Psi.
//!
//! The original keeps both sets as pictures of 640 by 400 pixels. Their radii
//! follow a formula, found by measuring them: ring n of the first set starts
//! at (16 n)^(1/1.4) pixels, those of the second are 12 pixels wide.

use std::f32::consts::PI;

use super::{FRAMES, Kind, Look, Part, sine};
use crate::canvas::{BLACK, Canvas, Rgb, WHITE, blend, vga};
use crate::cells::Colours;
use crate::glyphs::{Set, dither};
use crate::text::{self, Cell, Grid, Window, brightness};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Circles: one set of rings is the paper, the other the ink on it.",
    ),
    (
        Kind::Second,
        "Circles: characters by weight; the crossings still show, as in print.",
    ),
    (
        Kind::Mosaic,
        "Circles: Mosaic, the sharpest rings, in flat colour.",
    ),
    (Kind::Blocks, "Circles: blocks, the plain picture."),
];

/// Pictures of the single set at the start: it comes out of black in the first
/// half and goes into white in the second.
const ALONE: i32 = 256;
/// Pictures until the second set starts to swing, and between its steps.
const CALM: i32 = 70 * 5;
const SWING: i32 = 16;

/// The first set's greys and those it has under the second set.
const ONE: [i32; 8] = [30, 60, 50, 40, 30, 20, 10, 0];
const TWO: [i32; 8] = [0, 10, 20, 30, 40, 50, 60, 30];

/// The state of one picture.
#[derive(Clone, Copy)]
struct Now {
    alone: bool,
    frame: i32,
    /// The middle of both sets.
    one: [f32; 2],
    two: [f32; 2],
    /// How far the second set swings, 0 to 15.
    swing: i32,
    fade: (Rgb, f32),
    /// Rings are drawn this much larger where cells are few.
    zoom: f32,
}

pub struct Circles {
    /// Pictures until the flash.
    crossing: f64,
    tones: Set,
    /// So few that the rings stay whole.
    few: Set,
    now: Now,
    /// The ring of the first set for every quarter pixel of radius.
    rings: Vec<u8>,
}

impl Circles {
    /// `flash`: seconds from the start until both sets go into white.
    pub fn new(flash: f64) -> Self {
        Self {
            crossing: flash * FRAMES,
            tones: Set::ramp(" .:-=+ox*X#8@"),
            few: Set::ramp(" .:oO@"),
            now: state(0, 0.0, 1.0),
            rings: (0..8000)
                .map(|quarter| (((quarter as f32 / 4.0 + 1.0).powf(1.4) / 16.0) as u32 & 7) as u8)
                .collect(),
        }
    }

    fn ring(&self, now: &Now, x: f32, y: f32) -> usize {
        let (dx, dy) = (x - now.one[0], y - now.one[1]);
        let radius = (dx * dx + dy * dy).sqrt() / now.zoom;
        let ring = self.rings[((radius * 4.0) as usize).min(self.rings.len() - 1)];
        // The colours move inwards by one ring a picture.
        (i32::from(ring) - now.frame).rem_euclid(8) as usize
    }

    /// The place seen from the middle of the second set.
    fn from_two(now: &Now, x: f32, y: f32) -> [f32; 2] {
        let wave = if now.swing > 0 {
            // Interpolated, for a line of the screen is less than a step.
            let angle = (now.frame * 7) as f32 + 9.0 * y;
            (angle / 512.0 * PI).sin() * 32.0 * now.swing as f32 / 15.0
        } else {
            0.0
        };
        [x + wave - now.two[0], y - now.two[1]]
    }

    fn inside_two(now: &Now, x: f32, y: f32) -> bool {
        let [dx, dy] = Self::from_two(now, x, y);
        !now.alone && (((dx * dx + dy * dy).sqrt() / now.zoom + 1.0) as i32 / 12) & 1 == 1
    }

    fn colour(&self, now: &Now, x: f32, y: f32) -> Rgb {
        let ring = self.ring(now, x, y);
        if now.alone {
            return if ring == 0 { teal() } else { BLACK };
        }
        grey(ring, Self::inside_two(now, x, y))
    }

    /// The first set as paper and the second as ink.
    fn cross(&self, canvas: &Canvas, grid: &mut Grid) {
        let now = &self.now;
        let view = canvas.view(0.0, 200.0);
        let (wide, high) = canvas.cell();
        const ACROSS: usize = 3;
        const DOWN: usize = 4;
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let (mut paper, mut ink) = ([0.0f32; 3], [0.0f32; 3]);
                let mut inked = 0;
                for i in 0..ACROSS * DOWN {
                    let dx = ((i % ACROSS) as f32 + 0.5) / ACROSS as f32;
                    let dy = ((i / ACROSS) as f32 + 0.5) / DOWN as f32;
                    let x = ((col as f32 + dx) * wide as f32 - view.x0) / view.sx;
                    let y = ((row as f32 + dy) * high as f32 - view.y0) / view.sy;
                    let ring = self.ring(now, x, y);
                    let one = grey(ring, false);
                    for (sum, value) in paper.iter_mut().zip(one) {
                        *sum += f32::from(value);
                    }
                    if Self::inside_two(now, x, y) {
                        inked += 1;
                        for (sum, value) in ink.iter_mut().zip(grey(ring, true)) {
                            *sum += f32::from(value);
                        }
                    }
                }
                let count = (ACROSS * DOWN) as f32;
                let paper = paper.map(|v| (v / count) as u8);
                let ink = ink.map(|v| (v / inked.max(1) as f32) as u8);
                let x = ((col as f32 + 0.5) * wide as f32 - view.x0) / view.sx;
                let y = ((row as f32 + 0.5) * high as f32 - view.y0) / view.sy;
                let glyph = if inked * 2 > ACROSS * DOWN {
                    along(Self::from_two(now, x, y))
                } else {
                    ' '
                };
                let cell = if grid.plain() {
                    if glyph == ' ' {
                        let light = brightness(paper) * 0.5;
                        let old = grid.old(col, row).glyph;
                        let tone = self.tones.tone(light, dither(col, row) * 0.5, old);
                        Cell {
                            glyph: tone.char,
                            ink: text::DIM,
                            paper: BLACK,
                        }
                    } else {
                        Cell {
                            glyph,
                            ink: text::strength(ink.map(|v| v.saturating_add(100))),
                            paper: BLACK,
                        }
                    }
                } else {
                    // Where the second set lies, the paper turns to its colour
                    // too, for a character covers little of its cell.
                    let part = inked as f32 / count;
                    let light = brightness(ink);
                    Cell {
                        glyph,
                        ink: blend([190, 120, 150], [255, 246, 214], light * 1.3),
                        paper: blend(
                            blend(BLACK, tinted(paper), 0.7),
                            blend([26, 8, 22], [196, 96, 128], light),
                            part,
                        ),
                    }
                };
                grid.set(col, row, self.faded(cell, grid.plain()));
            }
        }
    }

    fn faded(&self, mut cell: Cell, plain: bool) -> Cell {
        let (to, part) = self.now.fade;
        if plain {
            if part > 0.5 {
                cell = Cell {
                    glyph: ' ',
                    ink: to,
                    paper: to,
                };
            }
            return cell;
        }
        cell.ink = blend(cell.ink, to, part);
        cell.paper = blend(cell.paper, to, part);
        cell
    }
}

/// The paper of the first set, a little bluer than the original's grey, so
/// that the two layers are told apart.
fn tinted(grey: Rgb) -> Rgb {
    let [r, g, b] = grey.map(f32::from);
    [
        (r * 0.62) as u8,
        (g * 0.86) as u8,
        (b * 1.1).min(255.0) as u8,
    ]
}

fn teal() -> Rgb {
    [0, 30, 40].map(vga)
}

fn grey(ring: usize, two: bool) -> Rgb {
    let (level, green) = if two { (TWO[ring], 7) } else { (ONE[ring], 8) };
    [level, level * green / 9, level].map(vga)
}

/// The character that runs along a ring at this place seen from its middle.
fn along([dx, dy]: [f32; 2]) -> char {
    // The original's pixels are higher than wide by a fifth.
    let (dx, dy) = (dx, dy * 1.2);
    let steep = dx.abs() / dy.abs().max(0.01);
    match steep {
        3.2.. => {
            if dx < 0.0 {
                '('
            } else {
                ')'
            }
        }
        0.62.. => {
            if (dx < 0.0) == (dy < 0.0) {
                '/'
            } else {
                '\\'
            }
        }
        _ => '-',
    }
}

fn state(frame: i32, crossing: f64, zoom: f32) -> Now {
    let middle = [160.0, 100.0];
    if frame < ALONE {
        let fader = (frame * 2 + 2).min(512);
        return Now {
            alone: true,
            frame,
            one: middle,
            two: middle,
            swing: 0,
            fade: if fader <= 256 {
                (BLACK, 1.0 - fader as f32 / 256.0)
            } else {
                // The original adds to every colour until all is white.
                (WHITE, (fader - 256) as f32 / 63.0)
            },
            zoom,
        };
    }
    let frame = frame - ALONE;
    let swing = ((frame - CALM) / SWING).clamp(0, 15);
    let turn = |start: i32, speed: i32| {
        let angle = start + frame * speed;
        [
            160.0 - sine(angle) as f32 / 4.0,
            100.0 - sine(angle + 256) as f32 / 4.0,
        ]
    };
    let one = turn(0, 5);
    let two = turn(211, 7);
    let white = (f64::from(frame + ALONE) - crossing) / 4.0;
    Now {
        alone: false,
        frame,
        one,
        two,
        swing,
        fade: (WHITE, white.max(0.0) as f32),
        zoom,
    }
}

impl Part for Circles {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        // Fewer and wider rings where a cell would hold several of them.
        let zoom = (110.0 / canvas.cols as f32).clamp(1.0, 1.4);
        self.now = state((time * FRAMES) as i32, self.crossing, zoom);
        let now = self.now;
        if canvas.kind == Kind::First && !now.alone {
            return;
        }
        let view = canvas.view(0.0, 200.0);
        let line = canvas.line_colour(teal());
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let [u, v] = view.back(x, y);
                let colour = self.colour(&now, u, v);
                canvas.px[y * canvas.w + x] = colour;
                if now.alone && colour != BLACK {
                    canvas.lines[y * canvas.w + x] = line;
                }
            }
        }
        canvas.fade(now.fade.0, now.fade.1);
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        if canvas.kind == Kind::Second {
            text::weights(grid, canvas, &self.few, 0.75, 0.0);
            return;
        }
        if !self.now.alone {
            self.cross(canvas, grid);
            return;
        }
        grid.cells.fill(text::EMPTY);
        let window = Window::new(canvas);
        let view = canvas.view(0.0, 200.0);
        let (wide, high) = canvas.cell();
        let least = (wide * high / 5).max(1);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let mut count = 0;
                window.pixels(col, row, |_, at| count += usize::from(canvas.lines[at] > 0));
                let mut cell = text::EMPTY;
                if count >= least {
                    let x = ((col as f32 + 0.5) * wide as f32 - view.x0) / view.sx;
                    let y = ((row as f32 + 0.5) * high as f32 - view.y0) / view.sy;
                    cell.glyph = along([x - self.now.one[0], y - self.now.one[1]]);
                    let full = if grid.colours == Colours::None {
                        text::NORMAL
                    } else {
                        // Thin characters need more light than a full line.
                        [40, 200, 240]
                    };
                    cell.ink = full;
                }
                grid.set(col, row, self.faded(cell, grid.plain()));
            }
        }
    }
}
