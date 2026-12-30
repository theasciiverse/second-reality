//! Mosaic: every cell gets the block, sextant or slanted wedge that comes
//! closest to its piece of the picture, in two colours, so edges have real
//! slopes. The shapes are those of the Unicode charts (Block Elements, and
//! Symbols for Legacy Computing from U+1FB00). FreeFall, Beneath a
//! Typographic Sky and nomnum in Asciiverse draw this way; this is a version
//! of its own. Fonts without the wedges get quadrants.

use std::sync::OnceLock;

use crate::canvas::{BLACK, Canvas, Rgb};
use crate::cells::Colours;
use crate::glyphs::{FIELDS, HIGH, WIDE};
use crate::text::{self, Cell, Grid, Window};

/// A shape covers these fields of a cell.
struct Shape {
    char: char,
    fields: u32,
    slanted: bool,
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
    let split = |shape: &Shape| {
        let mut inside = [0.0f32; 3];
        let mut bits = shape.fields;
        while bits != 0 {
            let rgb = fields[bits.trailing_zeros() as usize];
            for i in 0..3 {
                inside[i] += f32::from(rgb[i]);
            }
            bits &= bits - 1;
        }
        let count = shape.fields.count_ones() as f32;
        let outside: [f32; 3] = std::array::from_fn(|i| total[i] - inside[i]);
        let rest = FIELDS as f32 - count;
        let left = energy - square(inside, count) - square(outside, rest);
        (left, mean(inside, count), mean(outside, rest))
    };
    let usable = if wedges { shapes().len() } else { QUADRANTS };
    let mut upright = (spread, flat);
    let mut slope = (spread, flat);
    let mut kept = None;
    for shape in &shapes()[..usable] {
        let (left, ink, paper) = split(shape);
        let cell = Cell {
            glyph: shape.char,
            ink,
            paper,
        };
        if shape.char == old.glyph {
            kept = Some((left, cell));
        }
        let best = if shape.slanted {
            &mut slope
        } else {
            &mut upright
        };
        if left < best.0 {
            *best = (left, cell);
        }
    }
    let best = if slope.0 < upright.0 * SLOPE {
        slope
    } else {
        upright
    };
    match kept {
        Some((left, cell)) if left <= best.0 + KEEP_ERROR => cell,
        _ => best.1,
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

/// The whole canvas.
pub fn picture(grid: &mut Grid, canvas: &Canvas) {
    let window = Window::new(canvas);
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            let cell = cell(grid, &window, col, row);
            grid.set(col, row, cell);
        }
    }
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
