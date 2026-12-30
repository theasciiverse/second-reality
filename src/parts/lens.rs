//! A picture comes in, and a glass ball bounces over it. From LENS/MAIN.C,
//! CALC.C and ASM.ASM by Psi; picture by Marvel.

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Image, Picture, Rgb, vga};
use crate::glyphs::Set;
use crate::mosaic;
use crate::stamps;
use crate::text::{self, Cell, Grid, Window};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Lens: a picture of characters, and the glass shows them enlarged.",
    ),
    (
        Kind::Second,
        "Lens: small characters everywhere, bent by the glass as light is.",
    ),
    (Kind::Mosaic, "Lens: Mosaic, a real glass over the picture."),
    (Kind::Blocks, "Lens: blocks, the plain picture."),
];

/// Pictures the ball is there.
const BALL: usize = 715;
/// Pictures until the picture has come in; six steps are made in each.
const REVEAL: usize = 80;
/// The glass: width and height, and its middle.
const WIDE: usize = 150;
const HIGH: usize = 120;
const MIDDLE: [f32; 2] = [76.0, 58.0];
/// What the clear glass and its two shines add, in the demo's levels.
const TINTS: [[i32; 3]; 3] = [[0, 5, 15], [0, 7, 26], [0, 9, 37]];

/// What a pixel of the canvas in the ball is.
const GLASS: u16 = 1;
const LETTER: u16 = 2;

pub struct Lens {
    face: Image,
    glass: &'static [u8],
    path: Vec<[i16; 2]>,
    tones: Set,
    /// Seconds from the start until the ball falls.
    fall: f64,
    /// Where the ball is, and how strong its colour is; none before it falls.
    ball: Option<([f32; 2], f32)>,
}

/// The numbers of LENS.EXP: the glass's path and the turning picture's.
pub fn paths() -> (Vec<[i16; 2]>, Vec<[i16; 4]>) {
    let words: Vec<i16> = include_bytes!("../../data/lens.pth")
        .as_chunks::<2>()
        .0
        .iter()
        .map(|w| i16::from_le_bytes(*w))
        .collect();
    let (ball, turning) = words[2..].split_at(words[1] as usize);
    (
        ball.as_chunks::<2>().0.to_vec(),
        turning.as_chunks::<4>().0.to_vec(),
    )
}

pub fn face() -> Image {
    Picture::load(include_bytes!("../../data/face.pic")).rgb()
}

impl Lens {
    /// Pictures from the fall of the ball to the end.
    pub const LENGTH: f64 = 720.0;

    /// `fall`: seconds from the start until the ball falls.
    pub fn new(fall: f64) -> Self {
        Self {
            face: face(),
            glass: include_bytes!("../../data/lens.dat"),
            path: paths().0,
            tones: stamps::ramp(),
            fall,
            ball: None,
        }
    }

    /// Which part of the glass is at a place of the screen: 1 clear, 2 and 3
    /// shining, or nothing.
    fn glass(&self, middle: [f32; 2], x: f32, y: f32) -> Option<usize> {
        let x = x - middle[0] + MIDDLE[0];
        let y = y - middle[1] + MIDDLE[1];
        if !(0.0..WIDE as f32).contains(&x) || !(0.0..HIGH as f32).contains(&y) {
            return None;
        }
        let kind = usize::from(self.glass[y as usize * WIDE + x as usize]);
        (1..=3).contains(&kind).then_some(kind)
    }
}

/// Where the glass shows the place (`x`, `y`) from its middle; the original's
/// formula, without the roughness it adds by chance.
fn bent(x: f32, y: f32) -> [f32; 2] {
    let left = (59.0 * 59.0 + 50.0 * 50.0 - (x * x + (y * 1.125) * (y * 1.125))).max(1.0);
    let shrink = 250.0 / left.powf(0.69);
    [x * shrink, y * shrink]
}

/// The picture comes in along two bent fronts that leave each line in
/// opposite directions. Tells whether they have passed a place.
fn revealed(frame: usize, x: f32, y: f32) -> bool {
    if frame >= REVEAL {
        return true;
    }
    let steps = (frame + 1) as f32 * 6.0;
    let start = 170.0 + (100.0 - y) * 50.0 / 64.0;
    let whole = |speed: f32| (speed as i32 & !7) as f32 / 64.0;
    let right = whole(23.0 + y / 5.0);
    let left = whole(23.0 + (199.0 - y) / 5.0 + 7.0);
    x >= start - left * steps && x <= start + right * steps
}

impl Part for Lens {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let view = canvas.view(0.0, 200.0);
        let frame = (time * FRAMES) as usize;
        canvas.paint(view, |[u, v]| {
            let inside = (0.0..320.0).contains(&u) && (0.0..200.0).contains(&v);
            (inside && revealed(frame, u, v)).then(|| self.face.sample(u, v))
        });
        self.ball = None;
        let since = (time - self.fall) * FRAMES;
        if since < 0.0 {
            return;
        }
        // The ball stops where it is when its time is over: below the screen.
        let n = (since as usize).min(BALL).min(self.path.len() - 1);
        let middle = self.path[n].map(f32::from);
        // The picture in the glass comes in after the glass itself.
        let clear = ((since - 32.0) / 2.0 / 31.0).clamp(0.0, 1.0) as f32;
        self.ball = Some((middle, clear));
        let (wide, high) = canvas.cell();
        // Letters some five cells wide in the middle of the glass, but never
        // so small that they are cells again.
        let tile = (6.0 * wide as f32 / view.sx / 1.55).clamp(8.5, 18.0);
        let tall = (tile * 1.15).max(2.4 * high as f32 / view.sy / 1.55);
        let letters = canvas.kind == Kind::First;
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let [u, v] = view.back(x, y);
                let Some(kind) = self.glass(middle, u, v) else {
                    continue;
                };
                let [dx, dy] = bent(u - middle[0], v - middle[1]);
                let (px, py) = (middle[0] + dx, middle[1] + dy);
                let look = |x: f32, y: f32| -> Rgb {
                    let inside = (0.0..320.0).contains(&x) && (0.0..200.0).contains(&y);
                    if inside {
                        self.face.sample(x, y)
                    } else {
                        BLACK
                    }
                };
                let mut colour = look(px, py);
                let mut mark = GLASS;
                if letters {
                    let (col, row) = ((px / tile).floor(), (py / tall).floor());
                    let stamp = stamps::stamp(look((col + 0.5) * tile, (row + 0.5) * tall));
                    let cover = stamps::cover(stamp, px / tile - col, py / tall - row);
                    // Towards the rim they are too narrow to be read.
                    let out = (dx / 68.0).hypot(dy / 60.0).min(1.0);
                    colour = stamps::print(colour, cover, 1.0 - out.powi(3));
                    if cover > 0.5 && clear > 0.3 {
                        mark = LETTER;
                    }
                }
                let tint = TINTS[kind - 1].map(vga);
                canvas.px[y * canvas.w + x] = std::array::from_fn(|i| {
                    (f32::from(colour[i]) * clear + f32::from(tint[i])).min(255.0) as u8
                });
                canvas.marks[y * canvas.w + x] = mark;
            }
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        text::weights(grid, canvas, &self.tones, 0.62, 0.5);
        if canvas.kind == Kind::Second {
            return;
        }
        let window = Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                if window.mark(col, row).0 >= 0.5 {
                    let cell = if grid.plain() {
                        // Empty glass is not nothing.
                        mosaic::stark(grid, &window, col, row, LETTER).unwrap_or(Cell {
                            glyph: '·',
                            ink: text::DIM,
                            paper: BLACK,
                        })
                    } else {
                        mosaic::cell(grid, &window, col, row)
                    };
                    grid.set(col, row, cell);
                }
            }
        }
    }
}
