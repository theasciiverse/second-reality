//! A picture drops in and wobbles like jelly. From JPLOGO/JP.C by Psi;
//! picture by Marvel.

use super::{FRAMES, Kind, Look, Part, sine};
use crate::canvas::{BLACK, Canvas, Image, Picture};
use crate::glyphs::Set;
use crate::mosaic;
use crate::text::{self, Edges, Grid, Style};

const LOOKS: [Look; 3] = [
    (
        Kind::First,
        "Jumping picture: Mosaic; the joke is its shape, so wedges draw the edge.",
    ),
    (
        Kind::Second,
        "Jumping picture: characters by form and weight, the way of AAlib.",
    ),
    (Kind::Blocks, "Jumping picture: blocks, the plain picture."),
];

/// Lines of the screen, and columns of the picture.
const LINES: f32 = 400.0;
const WIDE: i32 = 184;
/// Pictures of the wobbling, which moves for the first 511 of them.
const WOBBLE: usize = 700;
const MOVES: usize = 511;

pub struct Jelly {
    picture: Image,
    /// Lines from the top at which the picture is while it comes in.
    fall: Vec<f32>,
    /// Upper and lower edge for every picture, in lines.
    edges: Vec<[i32; 2]>,
    /// Seconds from the start until it is let go.
    release: f64,
    tones: Set,
    shapes: Set,
}

/// The edges as the original works them out before it starts, in whole
/// numbers: one step for every four pictures.
fn edges() -> Vec<[i32; 2]> {
    let whole = 400 * 16;
    let (mut upper, mut upper_speed) = (0, 500);
    let (mut lower, mut lower_speed) = (399 * 16, 500);
    let mut softer = 1;
    let mut halt = false;
    let mut over = 0;
    let mut steps = Vec::new();
    for step in 0..201 {
        if !halt {
            upper += upper_speed;
            lower += lower_speed;
            lower_speed += 16;
            if lower > whole {
                lower -= lower_speed;
                lower_speed = -lower_speed * softer / 8;
                if softer < 4 {
                    softer += 3;
                }
            }
            upper_speed += 16;
            let before = over;
            over = (lower - upper) - whole;
            if (over < 0) != (before < 0) {
                upper_speed = upper_speed * 7 / 8;
            }
            upper_speed += over / 8;
            lower_speed -= over / 8;
        }
        if step > 90 {
            if lower >= whole - 16 {
                lower = whole;
                halt = true;
            } else {
                lower_speed = 8;
            }
            upper = lower - whole;
        }
        steps.push([upper, lower]);
    }
    (0..=MOVES)
        .map(|n| {
            let (at, part) = (n / 4, (n % 4) as i32);
            std::array::from_fn(|i| (steps[at][i] * (3 - part) + steps[at + 1][i] * part) / 3 / 16)
        })
        .collect()
}

/// How far below its place the screen is while the picture comes down.
fn fall() -> Vec<f32> {
    let (mut place, mut speed) = (400 * 64, 64);
    let mut out = Vec::new();
    while place > 0 {
        place = (place - speed).max(0);
        speed += 6;
        out.push((place / 64) as f32);
    }
    out
}

impl Jelly {
    /// Seconds of the part when it is let go `release` seconds after its start.
    pub fn length(release: f64) -> f64 {
        release + WOBBLE as f64 / FRAMES
    }

    pub fn new(release: f64) -> Self {
        Self {
            picture: Picture::load(include_bytes!("../../data/jelly.pic")).rgb(),
            fall: fall(),
            edges: edges(),
            release,
            tones: Set::ramp(" .-:~;+=ixoawXm#8@"),
            shapes: Set::new("/\\|_-^()\"'`,.:;LJ7T"),
        }
    }
}

impl Part for Jelly {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let wobbling = time >= self.release;
        // The lines of the picture's edges and how far it bulges.
        let (upper, lower) = if wobbling {
            let n = ((time - self.release) * FRAMES) as usize;
            let [upper, lower] = self.edges[n.min(MOVES)];
            (upper as f32, lower as f32)
        } else {
            let n = (time * FRAMES) as usize;
            let above = self.fall.get(n).copied().unwrap_or(0.0);
            (-above, LINES - above)
        };
        let bulge = (400 - (lower - upper) as i32) / 8;
        let view = canvas.view(0.0, 200.0);
        for y in 0..canvas.h {
            let line = view.back(0, y)[1] * 2.0;
            if line < upper || line >= lower || !(0.0..LINES).contains(&line) {
                continue;
            }
            let row = (line - upper) * LINES / (lower - upper);
            let wide = WIDE as f32 + (sine((row * 32.0 / 25.0) as i32) * bulge) as f32 / 64.0;
            let wide = wide.clamp(140.0, 244.0);
            for x in 0..canvas.w {
                let u = (view.back(x, y)[0] - 160.0) / wide + 0.5;
                if (0.0..1.0).contains(&u) {
                    canvas.px[y * canvas.w + x] = self.picture.sample(u * WIDE as f32, row);
                }
            }
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        if canvas.kind == Kind::First && !grid.plain() {
            mosaic::picture(grid, canvas);
            return;
        }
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
