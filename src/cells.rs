//! Turns the canvas into terminal cells and sends only those that changed.
//! Every cell shows two by two blocks in two colours, or Braille dots.
//! The method comes from 130R's block character view.

use std::fmt::Write as _;
use std::sync::OnceLock;

use crate::canvas::{BLACK, Canvas};

/// A cell is sent again only when the new picture fits it better than what it
/// shows by more than this: the squared colour error summed over the four
/// blocks. Smaller differences cannot be seen and only cost bandwidth.
const KEEP_ERROR: i32 = 150;

const GLYPHS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];
/// Braille bits, line by line, left to right.
const DOTS: [u8; 8] = [0x01, 0x08, 0x02, 0x10, 0x04, 0x20, 0x40, 0x80];

type Rgb = [i32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colours {
    True,
    Palette,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    glyph: char,
    /// Which of the four blocks have the front colour.
    mask: u8,
    fg: Rgb,
    bg: Rgb,
}

/// A line of text laid over the picture, from cell (`col`, `row`).
pub struct Label {
    pub col: usize,
    pub row: usize,
    pub text: String,
    pub fg: [u8; 3],
    pub bg: [u8; 3],
}

pub struct Painter {
    colours: Colours,
    shown: Vec<Option<Cell>>,
    size: (usize, usize),
    blocks: Vec<Rgb>,
    text: Vec<Option<Cell>>,
    out: String,
}

impl Painter {
    pub fn new(colours: Colours) -> Self {
        Self {
            colours,
            shown: Vec::new(),
            size: (0, 0),
            blocks: Vec::new(),
            text: Vec::new(),
            out: String::new(),
        }
    }

    /// The next picture is sent whole.
    pub fn forget(&mut self) {
        self.size = (0, 0);
    }

    pub fn encode(&mut self, canvas: &Canvas, labels: &[Label]) -> &[u8] {
        let (cols, rows) = (canvas.cols, canvas.rows);
        self.out.clear();
        if self.size != (cols, rows) {
            self.size = (cols, rows);
            self.shown.clear();
            self.shown.resize(cols * rows, None);
            self.out.push_str("\x1b[0m\x1b[2J");
        }
        self.text.clear();
        self.text.resize(cols * rows, None);
        for label in labels.iter().filter(|label| label.row < rows) {
            for (col, glyph) in (label.col..cols).zip(label.text.chars()) {
                self.text[label.row * cols + col] = Some(Cell {
                    glyph,
                    mask: 0,
                    fg: label.fg.map(i32::from),
                    bg: label.bg.map(i32::from),
                });
            }
        }
        if !canvas.dots {
            self.average(canvas);
        }
        let mut pen: Option<(Rgb, Rgb)> = None;
        for row in 0..rows {
            let mut at = None;
            for col in 0..cols {
                let index = row * cols + col;
                let old = self.shown[index];
                let cell = if let Some(cell) = self.text[index] {
                    if old == Some(cell) {
                        continue;
                    }
                    cell
                } else if canvas.dots {
                    let cell = dot_cell(canvas, col, row);
                    let same = |old: Cell| {
                        old.glyph == cell.glyph
                            && (cell.glyph == ' ' || distance(old.fg, cell.fg) <= KEEP_ERROR)
                            && distance(old.bg, cell.bg) <= KEEP_ERROR
                    };
                    if old.is_some_and(same) {
                        continue;
                    }
                    cell
                } else {
                    let quad = self.quad(col, row, cols * 2);
                    let (mut cell, mut error) = best_cell(&quad);
                    if self.colours == Colours::Palette {
                        cell.fg = palette_rgb(nearest(cell.fg));
                        cell.bg = palette_rgb(nearest(cell.bg));
                        error = cell_error(&cell, &quad);
                    }
                    let keep = |old: Cell| {
                        old.glyph == GLYPHS[usize::from(old.mask)]
                            && cell_error(&old, &quad) <= error + KEEP_ERROR
                    };
                    if old.is_some_and(keep) {
                        continue;
                    }
                    cell
                };
                self.shown[index] = Some(cell);
                if at != Some(col) {
                    let _ = write!(self.out, "\x1b[{};{}H", row + 1, col + 1);
                }
                at = Some(col + 1);
                // A blank shows no front colour: keep the pen's.
                let fg = match pen {
                    Some((fg, _)) if cell.glyph == ' ' => fg,
                    _ => cell.fg,
                };
                write_pen(&mut self.out, self.colours, pen, fg, cell.bg);
                pen = Some((fg, cell.bg));
                self.out.push(cell.glyph);
            }
        }
        if pen.is_some() {
            self.out.push_str("\x1b[0m");
        }
        self.out.as_bytes()
    }

    /// Averages the canvas into two by two blocks per cell.
    fn average(&mut self, canvas: &Canvas) {
        let (wide, high) = (canvas.cols * 2, canvas.rows * 2);
        let (across, down) = (canvas.w / wide, canvas.h / high);
        let count = (across * down) as i32;
        self.blocks.clear();
        self.blocks.resize(wide * high, [0; 3]);
        for (y, line) in canvas.px.chunks_exact(canvas.w).enumerate() {
            let blocks = &mut self.blocks[y / down * wide..][..wide];
            for (block, pixels) in blocks.iter_mut().zip(line.chunks_exact(across)) {
                for pixel in pixels {
                    for (sum, value) in block.iter_mut().zip(pixel) {
                        *sum += i32::from(*value);
                    }
                }
            }
        }
        for block in &mut self.blocks {
            *block = block.map(|sum| sum / count);
        }
    }

    fn quad(&self, col: usize, row: usize, wide: usize) -> [Rgb; 4] {
        let top = row * 2 * wide + col * 2;
        let bottom = top + wide;
        [
            self.blocks[top],
            self.blocks[top + 1],
            self.blocks[bottom],
            self.blocks[bottom + 1],
        ]
    }
}

/// A canvas in dot mode holds two by four dots per cell in its first pixels.
fn dot_cell(canvas: &Canvas, col: usize, row: usize) -> Cell {
    let wide = canvas.cols * 2;
    let (mut bits, mut fg) = (0, [0; 3]);
    for (i, bit) in DOTS.iter().enumerate() {
        let pixel = canvas.px[(row * 4 + i / 2) * wide + col * 2 + i % 2];
        if pixel != BLACK {
            bits |= bit;
            for (most, value) in fg.iter_mut().zip(pixel) {
                *most = i32::from(value).max(*most);
            }
        }
    }
    Cell {
        glyph: match bits {
            0 => ' ',
            bits => char::from_u32(0x2800 + u32::from(bits)).unwrap_or(' '),
        },
        mask: 0,
        fg: fg.map(|value| value & !3),
        bg: [0; 3],
    }
}

fn distance(a: Rgb, b: Rgb) -> i32 {
    a.into_iter().zip(b).map(|(l, r)| (l - r) * (l - r)).sum()
}

fn cell_error(cell: &Cell, quad: &[Rgb; 4]) -> i32 {
    let mut error = 0;
    for (i, block) in quad.iter().enumerate() {
        let on = (cell.mask >> i) & 1 == 1;
        error += distance(*block, if on { cell.fg } else { cell.bg });
    }
    error
}

/// The mean of the blocks whose mask bit equals `on`.
fn mean(quad: &[Rgb; 4], mask: u8, on: bool) -> Rgb {
    let (mut sum, mut count) = ([0; 3], 0);
    for (i, block) in quad.iter().enumerate() {
        if ((mask >> i) & 1 == 1) == on {
            for (total, value) in sum.iter_mut().zip(block) {
                *total += value;
            }
            count += 1;
        }
    }
    if count == 0 {
        return sum;
    }
    // Steps of four are invisible and make runs of one colour longer. White
    // stays white.
    sum.map(|total| match total / count {
        252.. => 255,
        value => value & !3,
    })
}

/// The two colours and the shape that come closest to `quad`, with the error
/// that remains. Half of the shapes suffice: the others swap the colours.
fn best_cell(quad: &[Rgb; 4]) -> (Cell, i32) {
    let mut best: Option<(Cell, i32)> = None;
    for mask in 0..8u8 {
        let cell = Cell {
            glyph: GLYPHS[usize::from(mask)],
            mask,
            fg: mean(quad, mask, true),
            bg: mean(quad, mask, false),
        };
        let error = cell_error(&cell, quad);
        if best.is_none_or(|(_, least)| error < least) {
            best = Some((cell, error));
        }
    }
    best.expect("eight shapes were tried")
}

fn write_pen(out: &mut String, colours: Colours, pen: Option<(Rgb, Rgb)>, fg: Rgb, bg: Rgb) {
    let new_fg = pen.is_none_or(|(old, _)| old != fg);
    let new_bg = pen.is_none_or(|(_, old)| old != bg);
    if !new_fg && !new_bg {
        return;
    }
    out.push_str("\x1b[");
    if new_fg {
        write_colour(out, colours, 38, fg);
    }
    if new_bg {
        if new_fg {
            out.push(';');
        }
        write_colour(out, colours, 48, bg);
    }
    out.push('m');
}

fn write_colour(out: &mut String, colours: Colours, ground: u8, rgb: Rgb) {
    let _ = match colours {
        Colours::True => write!(out, "{ground};2;{};{};{}", rgb[0], rgb[1], rgb[2]),
        Colours::Palette => write!(out, "{ground};5;{}", nearest(rgb)),
    };
}

/// Levels of the six steps per channel in the 256-colour cube.
const CUBE_LEVELS: [i32; 6] = [0, 95, 135, 175, 215, 255];
/// The sixteen colours below the cube look different in every terminal.
const CUBE_START: usize = 16;
const GREY_START: usize = 232;

fn palette_rgb(index: u8) -> Rgb {
    let index = usize::from(index);
    if index >= GREY_START {
        return [8 + 10 * (index - GREY_START) as i32; 3];
    }
    let cube = index.saturating_sub(CUBE_START);
    [
        CUBE_LEVELS[cube / 36],
        CUBE_LEVELS[cube / 6 % 6],
        CUBE_LEVELS[cube % 6],
    ]
}

/// Nearest entry of the 256-colour palette, from a table built on first use.
fn nearest(rgb: Rgb) -> u8 {
    static TABLE: OnceLock<Vec<u8>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        (0..64 * 64 * 64)
            .map(|i| {
                nearest_uncached(
                    [i >> 12, i >> 6 & 63, i & 63].map(|v| if v == 63 { 255 } else { v * 4 }),
                )
            })
            .collect()
    });
    let [r, g, b] = rgb.map(|value| (value.clamp(0, 255) >> 2) as usize);
    table[r << 12 | g << 6 | b]
}

fn nearest_uncached(rgb: Rgb) -> u8 {
    (CUBE_START as u8..=u8::MAX)
        .min_by_key(|index| perceived_distance(rgb, palette_rgb(*index)))
        .expect("the palette has colours")
}

/// Colour distance that counts brightness and hue apart. With the palette's
/// coarse steps the plain distance turns blue skies purple.
fn perceived_distance(a: Rgb, b: Rgb) -> i32 {
    let brightness = |rgb: Rgb| (30 * rgb[0] + 59 * rgb[1] + 11 * rgb[2]) / 100;
    let (left, right) = (brightness(a), brightness(b));
    (left - right) * (left - right) + distance(a.map(|v| v - left), b.map(|v| v - right))
}
