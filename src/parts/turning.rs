//! The picture of the lens turns, comes close and goes far away. From
//! LENS/MAIN.C and ASM.ASM by Psi.

use super::lens::{face, paths};
use super::{FRAMES, Kind, Look, Part};
use crate::bands;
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
/// Places on the canvas from which on every second one is drawn.
const MANY: usize = 200_000;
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

    /// Place and turn at a time between two pictures of the original.
    fn place(&self, picture: f64) -> [f32; 4] {
        let last = self.path.len() - 1;
        let at = (picture as usize).min(last);
        let (from, to) = (self.path[at], self.path[(at + 1).min(last)]);
        let part = picture.fract() as f32;
        std::array::from_fn(|i| {
            let (from, to) = (f32::from(from[i]), f32::from(to[i]));
            // The picture repeats, and the way jumps back by whole pictures.
            let step = if i > 1 || (to - from).abs() < SIDE as f32 / 2.0 {
                to - from
            } else {
                0.0
            };
            from + step * part
        })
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
        let [x0, y0, dx, dy] = self.place(time * FRAMES);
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
        // Like rem_euclid(), which is a slow call: this runs for every place.
        let fold = |v: f32| {
            let whole = v as i32;
            let whole = whole - i32::from(whole as f32 > v);
            (whole & (SIDE as i32 - 1)) as f32 + (v - whole as f32)
        };
        // Both are powers of two.
        let (tiles, per_dot) = (SIDE / tile, 1.0 / tile as f32);
        let wide = canvas.w;
        // Very large windows have fewer places in a cell already.
        let fine_cells = canvas.cell().0 > 2;
        let (all, all_marks) = (&mut canvas.px, &mut canvas.marks);
        // In large windows, where a dot of the original covers several places,
        // every second one is enough, as in Canvas::paint().
        let stride = if fine_cells && all.len() > MANY { 2 } else { 1 };
        bands::lines(all, all_marks, wide * stride, |y, lines, marks| {
            // Along a line both places grow evenly.
            let [u, v] = view.back(0, y * stride);
            let (i, j, next) = (u / 2.0, v / 2.0 * 1.2, 0.5 / view.sx);
            let (first_x, first_y) = (x0 + dx * j + dy * i, y0 + dy * j - dx * i);
            for x in (0..wide).step_by(stride) {
                let along = x as f32 * next;
                let px = fold(first_x + dy * along);
                let py = fold(first_y - dx * along);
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
                    let (px, py) = (px * per_dot, py * per_dot);
                    let (col, row) = (px as usize & (tiles - 1), py as usize & (tiles - 1));
                    let stamp = stamps[row * tiles + col];
                    let part_of = |v: f32| v - v as i32 as f32;
                    let cover = stamps::cover(stamp, part_of(px), part_of(py));
                    colour = stamps::print(colour, cover, part);
                    marks[x..x + stride].fill(u16::from(cover > 0.5));
                }
                let colour = colour.map(|v| (f32::from(v) + light).min(255.0) as u8);
                lines[x..x + stride].fill(colour);
            }
            if stride > 1 {
                lines.copy_within(..wide, wide);
                marks.copy_within(..wide, wide);
            }
        });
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
