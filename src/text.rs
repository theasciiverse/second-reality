//! Pictures made of characters: from the canvas a part has drawn to the
//! characters, inks and papers of the terminal's cells.
//!
//! A cell has two colours, ink and paper, and even the heaviest letter covers
//! little more than a quarter of it. So the ink is lighter than the picture
//! and the paper darker (or the other way round on white), in such measure
//! that together they come close to the picture's own colour.

use crate::canvas::{BLACK, Canvas, Rgb, WHITE, blend};
use crate::cells::{Colours, palette_colour};
use crate::glyphs::{self, Glyph, Set, dither};
use crate::mosaic;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub glyph: char,
    pub ink: Rgb,
    pub paper: Rgb,
}

pub const EMPTY: Cell = Cell {
    glyph: ' ',
    ink: BLACK,
    paper: BLACK,
};

/// Ink of the three strengths a terminal has without colours.
pub const DIM: Rgb = [90; 3];
pub const NORMAL: Rgb = [170; 3];
pub const BOLD: Rgb = [255; 3];

/// A new colour is worth sending when it differs by more than this, squared
/// and summed over the channels. The ink covers less, so it may differ more.
const INK_STEP: i32 = 500;
const PAPER_STEP: i32 = 60;

/// The cells of the window, for the picture being made and the one before: a
/// character is only replaced when another one is clearly better.
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Cell>,
    before: Vec<Cell>,
    pub colours: Colours,
    /// The font has sextants and wedges.
    pub wedges: bool,
}

impl Grid {
    pub fn new(cols: usize, rows: usize, colours: Colours, wedges: bool) -> Self {
        Self {
            cols,
            rows,
            cells: vec![EMPTY; cols * rows],
            before: vec![EMPTY; cols * rows],
            colours,
            wedges,
        }
    }

    pub fn plain(&self) -> bool {
        self.colours == Colours::None
    }

    /// The cell of the picture before.
    pub fn old(&self, col: usize, row: usize) -> Cell {
        self.before[row * self.cols + col]
    }

    pub fn set(&mut self, col: usize, row: usize, cell: Cell) {
        self.cells[row * self.cols + col] = cell;
    }

    /// One character of light on the paper that is there.
    pub fn light(&mut self, col: usize, row: usize, glyph: char, ink: Rgb) {
        let paper = self.cells[row * self.cols + col].paper;
        let ink = if self.plain() { strength(ink) } else { ink };
        self.set(col, row, Cell { glyph, ink, paper });
    }

    /// Ends a picture: cells whose change nobody would see stay as they were.
    pub fn settle(&mut self) {
        for (cell, old) in self.cells.iter_mut().zip(&mut self.before) {
            if cell.ink == cell.paper {
                cell.glyph = ' ';
            }
            let same = old.glyph == cell.glyph
                && distance(old.paper, cell.paper) <= PAPER_STEP
                && (cell.glyph == ' ' || distance(old.ink, cell.ink) <= INK_STEP);
            if same {
                *cell = *old;
                continue;
            }
            // Steps of four are invisible and make runs of one colour longer.
            let round = |rgb: Rgb| rgb.map(|v| if v >= 252 { 255 } else { v & !3 });
            *cell = Cell {
                glyph: cell.glyph,
                ink: round(cell.ink),
                paper: round(cell.paper),
            };
            *old = *cell;
        }
    }
}

pub fn distance(a: Rgb, b: Rgb) -> i32 {
    a.iter()
        .zip(b)
        .map(|(l, r)| (i32::from(*l) - i32::from(r)).pow(2))
        .sum()
}

pub fn brightness(rgb: Rgb) -> f32 {
    (0.30 * f32::from(rgb[0]) + 0.59 * f32::from(rgb[1]) + 0.11 * f32::from(rgb[2])) / 255.0
}

/// Dim, normal or bold for a light that has no colour.
pub fn strength(rgb: Rgb) -> Rgb {
    match brightness(rgb) {
        ..0.35 => DIM,
        ..0.7 => NORMAL,
        _ => BOLD,
    }
}

#[derive(Clone, Copy)]
pub enum Edges<'a> {
    /// Nothing special: a character by its light, as everywhere.
    Tones,
    /// The character of a set that comes closest in form.
    Forms(&'a Set),
    /// The wedge or block that comes closest.
    Mosaic,
}

/// How a picture is put into characters.
pub struct Style<'a> {
    /// Characters for places without a shape, by their light.
    pub tones: &'a Set,
    /// What cells with an edge get.
    pub edges: Edges<'a>,
    /// Least and most light of the paper beside the picture's own.
    pub paper: [f32; 2],
    /// Dark ink on light paper where the picture is brighter than this.
    pub print: f32,
    /// The light that asks for the heaviest character, or on white paper the
    /// darkness.
    pub full: f32,
    /// How far tones are dithered, 0 to 1.
    pub dither: f32,
    /// Difference in a cell, 0 to 1, from which it counts as an edge.
    pub edge: f32,
}

/// The canvas pixels under one cell, with the fields of the measurements
/// they belong to.
pub struct Window<'a> {
    pub canvas: &'a Canvas,
    pub wide: usize,
    pub high: usize,
}

impl<'a> Window<'a> {
    pub fn new(canvas: &'a Canvas) -> Self {
        Self {
            wide: canvas.w / canvas.cols,
            high: canvas.h / canvas.rows,
            canvas,
        }
    }

    /// Calls `each` with the field and the place in the canvas of every pixel.
    #[inline(always)]
    pub fn pixels(&self, col: usize, row: usize, mut each: impl FnMut(usize, usize)) {
        let (fx, fy) = (glyphs::WIDE / self.wide, glyphs::HIGH / self.high);
        for y in 0..self.high {
            let line = (row * self.high + y) * self.canvas.w + col * self.wide;
            for x in 0..self.wide {
                each(y * fy * glyphs::WIDE + x * fx, line + x);
            }
        }
    }

    /// The canvas under the cell in the fields of the measurements.
    pub fn fields(&self, col: usize, row: usize) -> [Rgb; glyphs::FIELDS] {
        let across = glyphs::WIDE / self.wide;
        let down = glyphs::HIGH / self.high;
        std::array::from_fn(|i| {
            let (x, y) = (i % glyphs::WIDE / across, i / glyphs::WIDE / down);
            self.canvas.px[(row * self.high + y) * self.canvas.w + col * self.wide + x]
        })
    }

    pub fn mean(&self, col: usize, row: usize) -> Rgb {
        let (mut sum, mut count) = ([0u32; 3], 0);
        self.pixels(col, row, |_, at| {
            for (sum, value) in sum.iter_mut().zip(self.canvas.px[at]) {
                *sum += u32::from(value);
            }
            count += 1;
        });
        sum.map(|sum| (sum / count) as u8)
    }

    /// How much of the cell carries a mark, and the mark that has most of it.
    pub fn mark(&self, col: usize, row: usize) -> (f32, u16) {
        let mut found = [(0u16, 0u32); 4];
        let (mut marked, mut count) = (0, 0);
        self.pixels(col, row, |_, at| {
            count += 1;
            let mark = self.canvas.marks[at];
            if mark == 0 {
                return;
            }
            marked += 1;
            if let Some(entry) = found.iter_mut().find(|e| e.0 == mark || e.1 == 0) {
                *entry = (mark, entry.1 + 1);
            }
        });
        let most = found.iter().max_by_key(|e| e.1).expect("four entries");
        (marked as f32 / count as f32, most.0)
    }

    /// The set's character closest in form to `cover`, given per pixel; `old`
    /// stays while it is nearly as good. Also returns how close it is, 0 to 1.
    pub fn fit(
        &self,
        col: usize,
        row: usize,
        set: &Set,
        old: char,
        cover: impl Fn(usize) -> f32,
    ) -> (&'static Glyph, f32) {
        let mut wanted = [0.0f32; glyphs::FIELDS];
        self.pixels(col, row, |field, at| wanted[field] = cover(at));
        // Coarse canvases fill only some fields: spread them.
        let (fx, fy) = (glyphs::WIDE / self.wide, glyphs::HIGH / self.high);
        if fx * fy > 1 {
            for i in 0..glyphs::FIELDS {
                let (x, y) = (i % glyphs::WIDE / fx * fx, i / glyphs::WIDE / fy * fy);
                wanted[i] = wanted[y * glyphs::WIDE + x];
            }
        }
        closest(&wanted, set, old)
    }

    /// Ink and paper for `glyph` over the cell's part of the picture.
    pub fn dress(&self, col: usize, row: usize, glyph: &Glyph, style: &Style) -> (Rgb, Rgb) {
        let (mut ink, mut paper) = ([0.0f32; 3], [0.0f32; 3]);
        let (mut inked, mut bare) = (1e-6, 1e-6);
        self.pixels(col, row, |field, at| {
            let cover = glyph.fields[field];
            inked += cover;
            bare += 1.0 - cover;
            let px = self.canvas.px[at];
            for i in 0..3 {
                let value = f32::from(px[i]);
                ink[i] += value * cover;
                paper[i] += value * (1.0 - cover);
            }
        });
        mix(
            ink.map(|v| v / inked),
            paper.map(|v| v / bare),
            glyph.weight,
            style,
        )
    }
}

pub fn closest(wanted: &[f32; glyphs::FIELDS], set: &Set, old: char) -> (&'static Glyph, f32) {
    let length = wanted.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
    let mut best = (set.glyphs[0], f32::MIN, 0.0);
    for glyph in &set.glyphs {
        let same: f32 = glyph.shape.iter().zip(wanted).map(|(a, b)| a * b).sum();
        let stay = if glyph.char == old { 0.05 } else { 0.0 };
        let score = same / length;
        if score + stay > best.1 {
            best = (glyph, score + stay, score);
        }
    }
    (best.0, best.2)
}

/// Spreads the light between an ink and a paper, given the picture's colour
/// under each.
pub fn mix(ink: [f32; 3], paper: [f32; 3], weight: f32, style: &Style) -> (Rgb, Rgb) {
    let whole = |rgb: [f32; 3]| rgb.map(|v| v.clamp(0.0, 255.0) as u8);
    let weight = weight.max(0.02);
    let light = brightness(whole(std::array::from_fn(|i| {
        ink[i] * weight + paper[i] * (1.0 - weight)
    })));
    if light >= style.print {
        // Printed: lift the paper towards white and let the ink pay for it.
        let lift = 0.3;
        let sheet: [f32; 3] = paper.map(|v| v + (255.0 - v) * lift);
        let pay = (1.0 - weight) / weight * lift;
        // Never black: the ink keeps the picture's colour.
        let dark = std::array::from_fn(|i| (ink[i] - (255.0 - paper[i]) * pay).max(ink[i] * 0.45));
        return (whole(dark), whole(sheet));
    }
    let [least, most] = style.paper;
    let brightest = ink.iter().fold(1.0f32, |a, b| a.max(*b));
    let gain = ((1.0 - (1.0 - weight) * least) / weight).min(255.0 / brightest);
    let rest = ((1.0 - weight * gain) / (1.0 - weight)).clamp(least, most);
    (whole(ink.map(|v| v * gain)), whole(paper.map(|v| v * rest)))
}

/// The light a surface of colour `rgb` has when it is made of characters.
fn level(rgb: Rgb, style: &Style) -> Rgb {
    const WEIGHT: f32 = 0.2;
    let (ink, paper) = mix(rgb.map(f32::from), rgb.map(f32::from), WEIGHT, style);
    blend(paper, ink, WEIGHT)
}

/// Puts one cell of the picture into a character: by form where the cell has
/// an edge, by light where it has none.
pub fn picture_cell(grid: &mut Grid, window: &Window, col: usize, row: usize, style: &Style) {
    let old = grid.old(col, row).glyph;
    let mean = window.mean(col, row);
    let px = &window.canvas.px;
    let mut glyph = None;
    if !matches!(style.edges, Edges::Tones) {
        // The channel with most difference tells the two sides apart.
        let (mut low, mut high) = ([255u8; 3], [0u8; 3]);
        window.pixels(col, row, |_, at| {
            for i in 0..3 {
                low[i] = low[i].min(px[at][i]);
                high[i] = high[i].max(px[at][i]);
            }
        });
        let i = (0..3).max_by_key(|i| high[*i] - low[*i]).expect("three");
        let range = f32::from(high[i] - low[i]);
        let edge = range / 255.0 > style.edge;
        if edge && matches!(style.edges, Edges::Mosaic) && !grid.plain() {
            // As light as the characters beside it come out.
            let mut cell = mosaic::cell(grid, window, col, row);
            cell.ink = level(cell.ink, style);
            cell.paper = level(cell.paper, style);
            grid.set(col, row, cell);
            return;
        }
        if let (true, Edges::Forms(shapes)) = (edge, style.edges) {
            let dark = brightness(mean) >= style.print;
            let from = f32::from(low[i]);
            let (found, same) = window.fit(col, row, shapes, old, |at| {
                let part = (f32::from(px[at][i]) - from) / range;
                if dark { 1.0 - part } else { part }
            });
            glyph = (same > 0.6).then_some(found);
        }
    }
    let light = brightness(mean);
    let glyph = glyph.unwrap_or_else(|| {
        let level = if light >= style.print {
            // Little ink where the page is white.
            (1.0 - light) / style.full
        } else {
            light / style.full
        };
        style
            .tones
            .tone(level, dither(col, row) * style.dither, old)
    });
    let cell = finish(grid, window, col, row, glyph, style, light);
    grid.set(col, row, cell);
}

fn finish(
    grid: &Grid,
    window: &Window,
    col: usize,
    row: usize,
    glyph: &Glyph,
    style: &Style,
    light: f32,
) -> Cell {
    if grid.plain() {
        if light >= style.print {
            // White paper is what a reversed blank is for.
            return Cell {
                glyph: glyph.char,
                ink: BLACK,
                paper: WHITE,
            };
        }
        if light < 0.015 {
            // Black is a blank, also where the lightest character is a brick.
            return EMPTY;
        }
        let ink = strength([(light / style.full * 255.0).min(255.0) as u8; 3]);
        return Cell {
            glyph: glyph.char,
            ink,
            paper: BLACK,
        };
    }
    let (mut ink, mut paper) = window.dress(col, row, glyph, style);
    if grid.colours == Colours::Palette {
        (ink, paper) = coarse(ink, paper, glyph.weight);
    }
    Cell {
        glyph: glyph.char,
        ink,
        paper,
    }
}

/// With 256 colours the paper lands on one of few steps; the ink makes up for
/// what that adds or takes.
pub fn coarse(ink: Rgb, paper: Rgb, weight: f32) -> (Rgb, Rgb) {
    let step = palette_colour(paper);
    let share = ((1.0 - weight) / weight.max(0.1)).min(4.0);
    let ink = std::array::from_fn(|i| {
        let lost = f32::from(paper[i]) - f32::from(step[i]);
        (f32::from(ink[i]) + lost * share).clamp(0.0, 255.0) as u8
    });
    (palette_colour(ink), step)
}

/// The whole canvas in one style.
pub fn picture(grid: &mut Grid, canvas: &Canvas, style: &Style) {
    let window = Window::new(canvas);
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            picture_cell(grid, &window, col, row, style);
        }
    }
}

/// Braille bits for the fields two across and four down in a cell.
pub const DOTS: [u32; 8] = [0x01, 0x08, 0x02, 0x10, 0x04, 0x20, 0x40, 0x80];

/// Lays the canvas's lines over the cells as rows of Braille dots.
pub fn dotted_lines(grid: &mut Grid, canvas: &Canvas) {
    let window = Window::new(canvas);
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            let (mut bits, mut front) = (0, 0);
            window.pixels(col, row, |field, at| {
                if canvas.lines[at] > 0 {
                    let (x, y) = (field % glyphs::WIDE, field / glyphs::WIDE);
                    bits |= DOTS[y * 4 / glyphs::HIGH * 2 + x * 2 / glyphs::WIDE];
                    front = front.max(canvas.lines[at]);
                }
            });
            if bits != 0 {
                let glyph = char::from_u32(0x2800 + bits).unwrap_or(' ');
                let ink = canvas.line_colours[usize::from(front) - 1];
                grid.light(col, row, glyph, ink);
            }
        }
    }
}

/// Lays the canvas's lines over the cells, drawn with the characters of
/// `set` that fit their course.
pub fn lines(grid: &mut Grid, canvas: &Canvas, set: &Set) {
    let window = Window::new(canvas);
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            // The line drawn last lies in front.
            let (mut count, mut front) = (0, 0);
            window.pixels(col, row, |_, at| {
                count += u32::from(canvas.lines[at] > 0);
                front = front.max(canvas.lines[at]);
            });
            // A corner of the cell touched by a line is not worth a character.
            let least = (window.wide * window.high / 9).max(1) as u32;
            if count < least {
                continue;
            }
            let old = grid.old(col, row).glyph;
            let (glyph, _) =
                window.fit(col, row, set, old, |at| f32::from(canvas.lines[at].min(1)));
            let ink = canvas.line_colours[usize::from(front) - 1];
            grid.light(col, row, glyph.char, ink);
        }
    }
}

/// Stars where nothing is marked.
pub fn stars_beside(grid: &mut Grid, canvas: &Canvas) {
    let window = Window::new(canvas);
    lay_stars(grid, canvas, |col, row| window.mark(col, row).0 == 0.0);
}

pub fn stars(grid: &mut Grid, canvas: &Canvas) {
    lay_stars(grid, canvas, |_, _| true);
}

/// Stars: a character each, high or low in its cell as the star is.
fn lay_stars(grid: &mut Grid, canvas: &Canvas, free: impl Fn(usize, usize) -> bool) {
    let (wide, high) = (canvas.w / canvas.cols, canvas.h / canvas.rows);
    for (x, y, colour) in &canvas.stars {
        let (col, row) = (*x as usize / wide, *y as usize / high);
        if col >= grid.cols || row >= grid.rows || !free(col, row) {
            continue;
        }
        let light = brightness(*colour);
        let place = (y / high as f32).fract();
        let glyph = match light {
            0.8.. if place > 0.25 && place < 0.75 => '*',
            0.6.. if place > 0.25 && place < 0.75 => '+',
            _ if place < 0.33 => '\'',
            _ if place < 0.7 => '·',
            _ => '.',
        };
        // Faint stars keep a trace of their colour, no more.
        let grey = (light * 215.0) as u8 + 40;
        grid.light(col, row, glyph, blend([grey; 3], *colour, 0.4));
    }
}

/// Empty cells of one paper.
pub fn blank(grid: &mut Grid, paper: Rgb) {
    let paper = if grid.plain() { BLACK } else { paper };
    grid.cells.fill(Cell {
        glyph: ' ',
        ink: WHITE,
        paper,
    });
}

/// The canvas with more contrast, for pictures that have to do without colour.
pub fn stark(canvas: &Canvas) -> Canvas {
    let mut out = canvas.clone();
    for px in &mut out.px {
        *px = px.map(|v| ((f32::from(v) - 48.0) * 1.6).clamp(0.0, 255.0) as u8);
    }
    out
}

/// The whole canvas in characters by weight. `full` is the light that asks for
/// the heaviest one.
pub fn weights(grid: &mut Grid, canvas: &Canvas, tones: &Set, full: f32, dither: f32) {
    let style = Style {
        tones,
        edges: Edges::Tones,
        paper: [0.35, 1.0],
        print: 0.93,
        full,
        dither,
        edge: 1.0,
    };
    picture(grid, canvas, &style);
}
