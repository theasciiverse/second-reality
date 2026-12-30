//! A flight over a landscape of waves. From COMAN/MAIN.C, DOLOOP.C and
//! ASM.ASM by Psi: every column looks along one ray over the land and hides
//! what lies behind a crest.

use std::f32::consts::TAU;

use super::{FRAMES, Kind, Look, Part, sine};
use crate::canvas::{BLACK, Canvas, Rgb, blend, vga};
use crate::glyphs::Set;
use crate::s3m::Score;
use crate::text::{self, Cell, Edges, Grid, Style, Window};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Sine field: each row of the land is a line, and near ones hide far ones.",
    ),
    (
        Kind::Second,
        "Sine field: the land filled with characters by weight, as in AAlib.",
    ),
    (
        Kind::Mosaic,
        "Sine field: Mosaic, blocks and wedges along the crests.",
    ),
    (
        Kind::Blocks,
        "Sine field: blocks, full colour and soft steps.",
    ),
];

/// Pictures of the PC's screen for one step of the flight. The original drew
/// as fast as the PC could; this is what a good one of its time managed.
const PACE: f64 = 2.0;
/// Values in a table of heights.
const LENGTH: usize = 32_768;
/// The furthest place a ray reaches, in steps.
const FAR: usize = 192;
/// The eye's line on the screen of 200, and how much a height of one counts
/// at a distance of one.
const EYE: f32 = 79.0;
const LENS: f32 = 25.6;
/// Lines the land lies below the screen before it rises.
const DEPTH: f32 = 160.0;
/// The land's mean height below the eye.
const BELOW: f32 = 240.0;

/// Where the flight is: the turn of the eye and the place in both tables.
#[derive(Clone, Copy, Default)]
struct Place {
    sway: i32,
    turn: i32,
    x: f32,
    y: f32,
}

impl Place {
    /// What a step across and a step ahead add to both places, for a turn.
    fn ways(turn: i32) -> [[f32; 2]; 2] {
        let turn = turn >> 3;
        let part = |by: i32| sine(turn + by) as f32 / 256.0;
        // Column 80 looks ahead; a ray has 160 steps to it. The tables hold
        // two bytes for every height.
        [
            [part(256) / 2.0, part(0) * 80.0],
            [-part(177) / 2.0, part(177 + 256) * 80.0],
        ]
    }

    fn step(&mut self) {
        self.sway += 4;
        self.turn += sine(self.sway) / 15;
        let [[_, x], [_, y]] = Self::ways(self.turn);
        self.x += x * 4.0;
        self.y += y * 4.0;
    }
}

pub struct Waves {
    heights: &'static [[u8; LENGTH]],
    colours: Vec<Rgb>,
    tones: Set,
    place: Place,
    done: usize,
    start: f64,
    sinks: f64,
    end: f64,
}

/// The original's palette for the land: blue, green on the slopes, red in the
/// valleys.
fn colours() -> Vec<Rgb> {
    let mut out = vec![BLACK; 256];
    for a in 0..256i32 {
        let green = ((230 - a) / 4 + sine(a * 4) / 32).clamp(0, 63);
        let blue = ((255 - a) / 3).min(63);
        let red = (40 - (a - 220).abs().min(40)) / 3;
        out[(223 - a * 22 / 26) as usize] = [red, green, blue].map(|v| vga(v * 9 / 6));
    }
    out[0] = BLACK;
    out
}

impl Waves {
    /// `begin`: when the part starts in the music.
    pub fn new(score: &Score, begin: f64) -> Self {
        Self {
            heights: include_bytes!("../../data/waves.dat")
                .as_chunks::<LENGTH>()
                .0,
            colours: colours(),
            tones: Set::ramp(" .:-=+*%#"),
            place: Place::default(),
            done: 0,
            start: score.time_of(93, 0) - begin,
            sinks: score.time_of(96, 64 - 29) - begin,
            end: score.time_of(96, 64 - 8) - begin,
        }
    }

    /// The land's height at two places of the tables.
    fn height(&self, x: f32, y: f32) -> f32 {
        let one = |table: &[u8; LENGTH], at: f32| {
            let floor = at.floor();
            let i = floor as i32 as usize % LENGTH;
            let value = |i: usize| f32::from(table[i % LENGTH] as i8);
            value(i) + (value(i + 1) - value(i)) * (at - floor)
        };
        one(&self.heights[0], x) + one(&self.heights[1], y)
    }

    /// The distances of the lines, near ones first, about `gap` lines of the
    /// screen apart where the land is flat.
    fn rows(gap: f32) -> Vec<usize> {
        let mut out = Vec::new();
        let mut line = 205.0 - EYE;
        while line > 0.0 {
            let far = (BELOW - 40.0) * LENS / line;
            if far as usize >= FAR {
                break;
            }
            out.push(far as usize);
            line -= gap;
        }
        out.dedup();
        out
    }
}

/// The character for the line that runs through a cell, by its slope or else
/// its height in the cell, and its colour.
fn stroke(canvas: &Canvas, col: usize, row: usize, old: char) -> Option<(char, u8)> {
    /// Characters for flat lines and where they lie in a cell.
    const FLAT: [(char, f32); 4] = [('\'', 0.2), ('-', 0.52), ('.', 0.76), ('_', 0.94)];
    /// Pixels up or down for one across from which a line is steep.
    const STEEP: f32 = 0.9;
    let (wide, high) = canvas.cell();
    let (mut first, mut last, mut sum, mut count) = (None, (0, 0), 0, 0);
    let mut colour = 0;
    for x in 0..wide {
        for y in 0..high {
            let line = canvas.lines[(row * high + y) * canvas.w + col * wide + x];
            if line > 0 {
                first.get_or_insert((x, y));
                last = (x, y);
                sum += y;
                count += 1;
                colour = colour.max(line);
                // The upper one of two lines.
                break;
            }
        }
    }
    let first: (usize, usize) = first?;
    if count * 2 < wide {
        return None;
    }
    let rise = last.1 as f32 - first.1 as f32;
    let slope = rise / (last.0 - first.0).max(1) as f32;
    let steep = STEEP * if "/\\".contains(old) { 0.7 } else { 1.0 };
    if slope.abs() > steep {
        return Some((if slope < 0.0 { '/' } else { '\\' }, colour));
    }
    let place = (sum as f32 / count as f32 + 0.5) / high as f32;
    let away = |(glyph, at): (char, f32)| {
        // The character there stays while it is nearly right.
        (at - place).abs() - if glyph == old { 0.08 } else { 0.0 }
    };
    FLAT.into_iter()
        .min_by(|a, b| away(*a).total_cmp(&away(*b)))
        .map(|(glyph, _)| (glyph, colour))
}

impl Part for Waves {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let frames = ((time - self.start) * FRAMES).max(0.0);
        if frames < 4.0 || time >= self.end {
            return;
        }
        let wanted = (frames / PACE) as usize;
        if wanted < self.done {
            (self.place, self.done) = (Place::default(), 0);
        }
        while self.done < wanted {
            self.place.step();
            self.done += 1;
        }
        // Between two steps the flight goes on evenly.
        let mut next = self.place;
        next.step();
        let part = (frames / PACE).fract() as f32;
        let mix = |a: f32, b: f32| a + (b - a) * part;
        let (x0, y0) = (mix(self.place.x, next.x), mix(self.place.y, next.y));
        let (from, to) = (Place::ways(self.place.turn), Place::ways(next.turn));
        let ways: [[f32; 2]; 2] =
            std::array::from_fn(|i| std::array::from_fn(|k| mix(from[i][k], to[i][k])));
        let sunk = ((time - self.sinks) * FRAMES).max(0.0) as f32;
        let sunk = (DEPTH - frames as f32).max(0.0) + sunk;

        let view = canvas.view(0.0, 200.0);
        let cell = canvas.cell().1 as f32 / view.sy;
        let lined = canvas.kind == Kind::First;
        let mut row_at = [usize::MAX; FAR];
        let rows = Self::rows(cell * 1.3);
        for (n, far) in rows.iter().enumerate() {
            row_at[*far] = n;
        }
        // The last place of every line: where, and whether it was seen.
        let mut last = vec![None; rows.len()];
        if lined {
            for i in 0..128 {
                canvas.line_colour(self.colours[i]);
            }
        }
        // A very large window has pixels finer than its characters need.
        let step = if canvas.w > 1000 { 2 } else { 1 };
        for x in (0..canvas.w).step_by(step) {
            let columns = x..(x + step).min(canvas.w);
            let across = view.back(x, 0)[0] / 2.0 - 80.0;
            let [dx, dy] = ways.map(|[side, ahead]| across * side + ahead);
            let mut top = canvas.h;
            // The colour of what was seen last, and whether land hides since.
            let (mut crest, mut hidden) = (0, false);
            // Every step near by, every second one far away.
            for far in (1..64).chain((64..FAR).step_by(2)) {
                let steps = far as f32 + 1.0;
                let curve = (far as f32 * 3.0 * TAU / FAR as f32).sin() * 16.0;
                let height = self.height(x0 + dx * steps, y0 + dy * steps) + curve - BELOW;
                let line = EYE + sunk - height * LENS / steps;
                let y = view.at(0.0, line)[1].max(0.0);
                let seen = (y as usize) < top;
                let colour = (height + 140.0 - (far / 8) as f32) as i32 & 255;
                if !seen {
                    hidden = true;
                } else {
                    // A crest hides land: it is a line as well.
                    if lined && hidden && top < canvas.h && top - y as usize > canvas.cell().0 {
                        canvas.lines[top * canvas.w..][columns.clone()].fill(crest);
                    }
                    (crest, hidden) = ((colour / 2 + 1) as u8, false);
                    let rgb = self.colours[colour as usize / 2];
                    for row in y as usize..top {
                        canvas.px[row * canvas.w..][columns.clone()].fill(rgb);
                    }
                    top = y as usize;
                }
                // Far away every second distance has no step of its own.
                let n = if far < 64 {
                    row_at[far]
                } else {
                    row_at[far].min(row_at[(far + 1).min(FAR - 1)])
                };
                if lined && n < last.len() {
                    let here = [x as f32, y];
                    if let Some(before) = last[n]
                        && seen
                    {
                        canvas.line(before, here, (colour / 2 + 1) as u8);
                    }
                    last[n] = seen.then_some(here);
                }
            }
            if lined && top < canvas.h {
                canvas.lines[top * canvas.w..][columns.clone()].fill(crest);
            }
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        if canvas.kind == Kind::Second {
            let style = Style {
                tones: &self.tones,
                edges: Edges::Tones,
                paper: [0.4, 0.8],
                print: 2.0,
                full: 0.45,
                dither: 0.5,
                edge: 1.0,
            };
            text::picture(grid, canvas, &style);
            return;
        }
        let window = Window::new(canvas);
        let plain = grid.plain();
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let land = window.mean(col, row);
                let paper = if plain {
                    BLACK
                } else {
                    blend(BLACK, land, 0.5)
                };
                let (glyph, ink) = (' ', land);
                grid.set(col, row, Cell { glyph, ink, paper });
            }
        }
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let old = grid.old(col, row).glyph;
                if let Some((glyph, colour)) = stroke(canvas, col, row, old) {
                    let ink = canvas.line_colours[usize::from(colour) - 1];
                    let ink = ink.map(|v| v.saturating_add(v / 3).saturating_add(90));
                    grid.light(col, row, glyph, ink);
                }
            }
        }
    }
}
