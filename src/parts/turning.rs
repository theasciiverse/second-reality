//! The picture of the lens turns, comes close and goes far away. From
//! LENS/MAIN.C and ASM.ASM by Psi.

use super::lens::{face, paths};
use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Image, WHITE};
use crate::glyphs::Set;
use crate::mosaic;
use crate::stamps;
use crate::text::{self, EMPTY, Grid, Window};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Rotozoomer: Mosaic from afar; close up the picture is made of letters.",
    ),
    (
        Kind::Second,
        "Rotozoomer: characters by weight, which stand while the picture turns.",
    ),
    (
        Kind::Mosaic,
        "Rotozoomer: Mosaic alone, for edges at every angle.",
    ),
    (Kind::Blocks, "Rotozoomer: blocks, the plain picture."),
];

/// Pictures of the part, and of the way into white at its end.
const LENGTH: usize = 2000;
const WHITEN: usize = 128;
/// Side of the picture, which repeats without end.
const SIDE: usize = 256;
/// Dots of the picture that one letter takes the place of, across and down: the
/// fewer the larger the window, so that letters come out at the same distance.
const TILES: [usize; 3] = [8, 4, 2];

pub struct Turning {
    picture: Image,
    /// The stamp for every tile, for each size of tile.
    stamps: [Vec<usize>; TILES.len()],
    path: Vec<[i16; 4]>,
    tones: Set,
    /// Letters have come out of the picture.
    letters: bool,
}

impl Turning {
    pub fn new() -> Self {
        let face = face();
        // The original's square: 256 of 320 columns, and lines a tenth closer.
        let mut px = vec![BLACK; SIDE * SIDE];
        for (i, px) in px.iter_mut().enumerate() {
            let line = (i / SIDE * 10 / 11).wrapping_sub(18);
            let line = if line < 200 { line } else { 0 };
            *px = face.px[line * face.w + i % SIDE + 32];
        }
        let picture = Image {
            w: SIDE,
            h: SIDE,
            px,
        };
        let stamps = TILES.map(|tile| {
            let tiles = SIDE / tile;
            (0..tiles * tiles)
                .map(|i| {
                    let mut sum = [0; 3];
                    for y in 0..tile {
                        for x in 0..tile {
                            let at = (i / tiles * tile + y) * SIDE + i % tiles * tile + x;
                            for (sum, value) in sum.iter_mut().zip(picture.px[at]) {
                                *sum += usize::from(value);
                            }
                        }
                    }
                    stamps::stamp(sum.map(|sum| (sum / tile / tile) as u8))
                })
                .collect()
        });
        Self {
            picture,
            stamps,
            path: paths().1,
            tones: stamps::ramp(),
            letters: false,
        }
    }
}

impl Part for Turning {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(WHITE);
        self.letters = false;
        let frame = (time * FRAMES) as usize;
        if frame >= LENGTH {
            return;
        }
        let [x0, y0, dx, dy] = self.path[frame.min(self.path.len() - 1)].map(f32::from);
        // Steps of the original's 160 columns and 100 lines, its lines a fifth
        // higher than wide.
        let (dx, dy) = (dx / 1024.0, dy / 1024.0);
        let view = canvas.view(0.0, 200.0);
        let step = dx.hypot(dy).max(0.001);
        // How many cells a tile is wide: from three on, letters come out.
        let dot = 2.0 * view.sx / canvas.cell().0 as f32;
        let size = TILES
            .iter()
            .position(|tile| *tile as f32 * dot < 5.0)
            .unwrap_or(TILES.len() - 1);
        let (tile, stamps) = (TILES[size], &self.stamps[size]);
        let cells = tile as f32 * dot / step;
        let part = if canvas.kind == Kind::First {
            ((cells - 3.2) / 3.0).clamp(0.0, 0.92)
        } else {
            0.0
        };
        self.letters = part > 0.5;
        let light = (15.0 - frame as f32).max(0.0) * 5.0 * 255.0 / 63.0;
        // Far away a cell holds many dots: take the mean of some of them.
        let fine = step * 160.0 / canvas.w as f32 * (320.0 * view.sx / canvas.w as f32);
        let fold = |v: f32| v.rem_euclid(SIDE as f32);
        let tiles = SIDE / tile;
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let [u, v] = view.back(x, y);
                let (i, j) = (u / 2.0, v / 2.0 * 1.2);
                let px = fold(x0 + dx * j + dy * i);
                let py = fold(y0 + dy * j - dx * i);
                let mut colour = self.picture.sample(px, py);
                if fine > 1.2 {
                    let other = self
                        .picture
                        .sample(fold(px + step * 0.5), fold(py + step * 0.5));
                    colour = std::array::from_fn(|i| {
                        ((u16::from(colour[i]) + u16::from(other[i])) / 2) as u8
                    });
                }
                if part > 0.0 {
                    let (px, py) = (px / tile as f32, py / tile as f32);
                    let (col, row) = (px as usize % tiles, py as usize % tiles);
                    let stamp = stamps[row * tiles + col];
                    let cover = stamps::cover(stamp, px.fract(), py.fract());
                    colour = stamps::print(colour, cover, part);
                    canvas.marks[y * canvas.w + x] = u16::from(cover > 0.5);
                }
                canvas.px[y * canvas.w + x] =
                    colour.map(|v| (f32::from(v) + light).min(255.0) as u8);
            }
        }
        if frame > LENGTH - WHITEN {
            let part = (frame - (LENGTH - WHITEN)) as f32 / 2.0 / 63.0;
            canvas.fade(WHITE, part.min(1.0));
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        if grid.plain() && self.letters {
            let window = Window::new(canvas);
            for row in 0..grid.rows {
                for col in 0..grid.cols {
                    let cell = mosaic::stark(grid, &window, col, row, 1).unwrap_or(EMPTY);
                    grid.set(col, row, cell);
                }
            }
        } else if canvas.kind == Kind::Second || grid.plain() {
            text::weights(grid, canvas, &self.tones, 0.62, 0.5);
        } else {
            mosaic::picture(grid, canvas);
        }
    }
}
