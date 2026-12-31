//! Mosaic: every cell gets the block, sextant or slanted wedge that comes
//! closest to its piece of the picture, in two colours, so edges have real
//! slopes. The shapes are those of the Unicode charts (Block Elements, and
//! Symbols for Legacy Computing from U+1FB00). FreeFall, Beneath a
//! Typographic Sky and nomnum in Asciiverse draw this way; this is a version
//! of its own. Fonts without the wedges get quadrants.

use std::sync::OnceLock;

use crate::bands;
use crate::canvas::{BLACK, Canvas, Rgb, WHITE};
use crate::cells::Colours;
use crate::glyphs::{FIELDS, HIGH, WIDE};
use crate::text::{self, Cell, Grid, Window};

/// A shape covers these fields of a cell.
struct Shape {
    char: char,
    fields: u32,
    slanted: bool,
    /// One divided by the number of fields inside and outside.
    shares: [f32; 2],
}

/// A cell stays until another shape fits better by this, the squared colour
/// error summed over the fields.
const KEEP_ERROR: f32 = 1200.0;
/// Differences below this, summed likewise, are not worth a shape.
const FLAT: f32 = 900.0;
/// A slope must leave less than this share of what the best upright shape
/// leaves, or thin stripes turn into zigzag.
const SLOPE: f32 = 0.7;

/// Where the wedges' lines end on the border of the cell: halves across,
/// thirds down.
type Point = (f32, f32);
const HALF: f32 = 0.5;
const ONE: f32 = 1.0 / 3.0;
const TWO: f32 = 2.0 / 3.0;

/// U+1FB3C to U+1FB51 in order: the line, and whether the lower left (or else
/// the lower right) corner is filled. U+1FB52 to U+1FB67 are their opposites.
const WEDGES: [(Point, Point, bool); 22] = [
    ((0.0, TWO), (HALF, 1.0), true),
    ((0.0, TWO), (1.0, 1.0), true),
    ((0.0, ONE), (HALF, 1.0), true),
    ((0.0, ONE), (1.0, 1.0), true),
    ((0.0, 0.0), (HALF, 1.0), true),
    ((0.0, ONE), (HALF, 0.0), false),
    ((0.0, ONE), (1.0, 0.0), false),
    ((0.0, TWO), (HALF, 0.0), false),
    ((0.0, TWO), (1.0, 0.0), false),
    ((0.0, 1.0), (HALF, 0.0), false),
    ((0.0, TWO), (1.0, ONE), false),
    ((HALF, 1.0), (1.0, TWO), false),
    ((0.0, 1.0), (1.0, TWO), false),
    ((HALF, 1.0), (1.0, ONE), false),
    ((0.0, 1.0), (1.0, ONE), false),
    ((HALF, 1.0), (1.0, 0.0), false),
    ((HALF, 0.0), (1.0, ONE), true),
    ((0.0, 0.0), (1.0, ONE), true),
    ((HALF, 0.0), (1.0, TWO), true),
    ((0.0, 0.0), (1.0, TWO), true),
    ((HALF, 0.0), (1.0, 1.0), true),
    ((0.0, ONE), (1.0, TWO), true),
];

/// The fields of which more than half lies inside.
fn covered(inside: impl Fn(f32, f32) -> bool) -> u32 {
    let mut fields = 0;
    for i in 0..FIELDS {
        let (x, y) = ((i % WIDE) as f32, (i / WIDE) as f32);
        let hits = (0..36)
            .filter(|n| {
                let dx = ((n % 6) as f32 + 0.5) / 6.0;
                let dy = ((n / 6) as f32 + 0.5) / 6.0;
                inside((x + dx) / WIDE as f32, (y + dy) / HIGH as f32)
            })
            .count();
        if hits > 18 {
            fields |= 1 << i;
        }
    }
    fields
}

fn shapes() -> &'static [Shape] {
    static SHAPES: OnceLock<Vec<Shape>> = OnceLock::new();
    SHAPES.get_or_init(|| {
        let mut out: Vec<Shape> = Vec::new();
        let mut add = |char: char, fields: u32, slanted: bool| {
            if !out.iter().any(|shape| shape.fields == fields) {
                out.push(Shape {
                    char,
                    fields,
                    slanted,
                    shares: [fields.count_ones(), fields.count_zeros()].map(|n| 1.0 / n as f32),
                });
            }
        };
        // The first eight hold everything that quadrants can do; the others
        // are the same with the colours exchanged.
        for (char, bits) in [
            ('▘', 1),
            ('▝', 2),
            ('▀', 3),
            ('▖', 4),
            ('▌', 5),
            ('▞', 6),
            ('▗', 8),
        ] {
            let quadrant = |x: f32, y: f32| usize::from(x >= 0.5) + 2 * usize::from(y >= 0.5);
            add(char, covered(|x, y| bits >> quadrant(x, y) & 1 == 1), false);
        }
        // Sextants: two across, three down, without the four patterns that
        // older characters have.
        let mut code = 0x1FB00;
        for bits in 1..63u32 {
            if bits == 21 || bits == 42 {
                continue;
            }
            let sixth = |x: f32, y: f32| usize::from(x >= 0.5) + 2 * ((y * 3.0) as usize).min(2);
            let char = char::from_u32(code).expect("a sextant");
            add(char, covered(|x, y| bits >> sixth(x, y) & 1 == 1), false);
            code += 1;
        }
        for (i, (a, b, left)) in WEDGES.into_iter().enumerate() {
            let side = |x: f32, y: f32| (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
            let filled = side(if left { 0.0 } else { 1.0 }, 1.0) > 0.0;
            let fields = covered(|x, y| (side(x, y) > 0.0) == filled);
            let char = |code: usize| char::from_u32((code + i) as u32).expect("a wedge");
            add(char(0x1FB3C), fields, true);
            add(char(0x1FB52), !fields, true);
        }
        out
    })
}

/// Shapes every font has.
const QUADRANTS: usize = 7;

/// The cell closest to `fields`. `old` stays while it is about as good.
pub fn best(fields: &[Rgb; FIELDS], wedges: bool, old: Cell) -> Cell {
    let mut total = [0.0f32; 3];
    let mut energy = 0.0;
    for rgb in fields {
        for i in 0..3 {
            let v = f32::from(rgb[i]);
            total[i] += v;
            energy += v * v;
        }
    }
    let square = |sum: [f32; 3], count: f32| sum.iter().map(|v| v * v).sum::<f32>() / count;
    let spread = energy - square(total, FIELDS as f32);
    let mean = |sum: [f32; 3], count: f32| sum.map(|v| (v / count + 0.5) as u8);
    let flat = Cell {
        glyph: ' ',
        ink: BLACK,
        paper: mean(total, FIELDS as f32),
    };
    if spread <= FLAT {
        return flat;
    }
    // The sums for all patterns of four fields at a time, so that a shape is
    // a few additions.
    let mut sums = [[[0.0f32; 4]; 16]; FIELDS.div_ceil(4)];
    for (four, sums) in fields.chunks(4).zip(&mut sums) {
        for bits in 1..1usize << four.len() {
            let last = bits.trailing_zeros() as usize;
            let rest = sums[bits & (bits - 1)];
            let [r, g, b] = four[last].map(f32::from);
            sums[bits] = [rest[0] + r, rest[1] + g, rest[2] + b, 0.0];
        }
    }
    let inside = |shape: &Shape| {
        let mut sum = [0.0f32; 4];
        for (i, sums) in sums.iter().enumerate() {
            let four = &sums[(shape.fields >> (4 * i) & 15) as usize];
            for lane in 0..4 {
                sum[lane] += four[lane];
            }
        }
        [sum[0], sum[1], sum[2]]
    };
    let outside = |inside: [f32; 3]| std::array::from_fn(|i| total[i] - inside[i]);
    // This runs a hundred times for every cell, so it does not divide.
    let error = |shape: &Shape| {
        let inside = inside(shape);
        let outside: [f32; 3] = outside(inside);
        let [mut within, mut without] = [0.0; 2];
        for (a, b) in inside.iter().zip(outside) {
            within += a * a;
            without += b * b;
        }
        energy - within * shape.shares[0] - without * shape.shares[1]
    };
    let paint = |shape: Option<&Shape>| {
        let Some(shape) = shape else { return flat };
        let inside = inside(shape);
        let count = shape.fields.count_ones() as f32;
        Cell {
            glyph: shape.char,
            ink: mean(inside, count),
            paper: mean(outside(inside), FIELDS as f32 - count),
        }
    };
    let usable = if wedges { shapes().len() } else { QUADRANTS };
    let mut upright = (spread, None);
    let mut slope = (spread, None);
    let mut kept = None;
    for shape in &shapes()[..usable] {
        let left = error(shape);
        if shape.char == old.glyph {
            kept = Some((left, shape));
        }
        let best = if shape.slanted {
            &mut slope
        } else {
            &mut upright
        };
        if left < best.0 {
            *best = (left, Some(shape));
        }
    }
    let best = if slope.0 < upright.0 * SLOPE {
        slope
    } else {
        upright
    };
    match kept {
        Some((left, shape)) if left <= best.0 + KEEP_ERROR => paint(Some(shape)),
        _ => paint(best.1),
    }
}

/// One cell of the canvas.
pub fn cell(grid: &Grid, window: &Window, col: usize, row: usize) -> Cell {
    let fields = window.fields(col, row);
    let mut cell = best(&fields, grid.wedges, grid.old(col, row));
    if grid.colours == Colours::Palette {
        cell.ink = crate::cells::palette_colour(cell.ink);
        cell.paper = crate::cells::palette_colour(cell.paper);
    }
    cell
}

/// Letters in the canvas in black and white, for terminals without colour:
/// where the mark is `ink`. None where the cell is all of one kind and dark.
pub fn stark(grid: &Grid, window: &Window, col: usize, row: usize, ink: u16) -> Option<Cell> {
    let mut fields = [BLACK; FIELDS];
    let (across, down) = (WIDE / window.wide, HIGH / window.high);
    window.pixels(col, row, |field, at| {
        if window.canvas.marks[at] == ink {
            for y in 0..down {
                for x in 0..across {
                    fields[field + y * WIDE + x] = WHITE;
                }
            }
        }
    });
    if fields == [BLACK; FIELDS] {
        return None;
    }
    // One strength for all of it, whichever side is the ink.
    let mut cell = best(&fields, grid.wedges, grid.old(col, row));
    let snap = |rgb: Rgb| if rgb[0] > 127 { text::NORMAL } else { BLACK };
    (cell.ink, cell.paper) = (snap(cell.ink), snap(cell.paper));
    if cell.ink == cell.paper {
        cell.glyph = ' ';
    }
    Some(cell)
}

/// The whole canvas.
pub fn picture(grid: &mut Grid, canvas: &Canvas) {
    let window = Window::new(canvas);
    let mut cells = std::mem::take(&mut grid.cells);
    let mut nothing = vec![(); cells.len()];
    bands::lines(&mut cells, &mut nothing, grid.cols, |row, cells, _| {
        for (col, place) in cells.iter_mut().enumerate() {
            *place = cell(grid, &window, col, row);
        }
    });
    grid.cells = cells;
}

/// Lines to print so that one can see whether the font has the wedges.
pub fn font_test() -> String {
    let mut out = String::from("A hill and a valley, with smooth slopes and no gaps or boxes:\n\n");
    for row in 0..3 {
        out.push_str("  ");
        for col in 0..36 {
            let fields: [Rgb; FIELDS] = std::array::from_fn(|i| {
                let x = col as f32 + ((i % WIDE) as f32 + 0.5) / WIDE as f32;
                let y = row as f32 + ((i / WIDE) as f32 + 0.5) / HIGH as f32;
                let hill = 1.5 + 1.4 * (x * 0.35).sin();
                if y > hill { [255; 3] } else { [0; 3] }
            });
            let cell = best(&fields, true, text::EMPTY);
            let light = |rgb: Rgb| rgb[0] > 127;
            out.push_str(match (light(cell.ink), light(cell.paper)) {
                (false, true) => "\x1b[7m",
                _ => "\x1b[0m",
            });
            out.push(cell.glyph);
        }
        out.push_str("\x1b[0m\n");
    }
    out + "\nIf it looks like that, --mosaic on is right. If not, --mosaic off.\n"
}
