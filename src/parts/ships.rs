//! Three ships fly over the horizon. From VISU/C/U2A.C by Psi.

use super::titles::{Horizon, Night};
use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Picture};
use crate::glyphs::Set;
use crate::mosaic;
use crate::scene::{BOTTOM, Scene, TOP};
use crate::text::{self, Edges, Grid, Style, Window};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Ships: wedges cut them out of the sky, characters give the hull its light.",
    ),
    (
        Kind::Second,
        "Ships: characters only, each picked because its form fits the spot.",
    ),
    (
        Kind::Mosaic,
        "Ships: Mosaic, blocks and wedges that follow every slope.",
    ),
    (
        Kind::Blocks,
        "Ships: blocks, the picture of the first version.",
    ),
];

pub struct Ships {
    night: Night,
    tones: Set,
    shapes: Set,
    scene: Scene,
    horizon: Horizon,
    length: usize,
}

impl Ships {
    pub fn new() -> Self {
        let mut scene = Scene::new(
            include_bytes!("../../data/ships/00m"),
            &[
                include_bytes!("../../data/ships/001"),
                include_bytes!("../../data/ships/002"),
                include_bytes!("../../data/ships/003"),
            ],
            include_bytes!("../../data/ships/0ab"),
            false,
        );
        Self {
            night: Night::new(),
            tones: Set::ramp(":;+=xoXO#M@"),
            shapes: Set::new(SHAPES),
            length: scene.length(),
            scene,
            horizon: Horizon::new(&Picture::load(include_bytes!("../../data/horizon.pic"))),
        }
    }
}

/// Characters whose form reads as an edge or a corner.
pub const SHAPES: &str = "dbqpPYL7JTV^v/\\|-_=~\"'`,.:!()<>[]jrFMHoA";

impl Part for Ships {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        // The ships' sky is the right half of the titles' picture.
        self.horizon.draw(canvas, 320.0);
        let frame = (time * FRAMES) as usize;
        if frame < self.length {
            self.scene.seek(frame);
            let view = canvas.view(TOP, BOTTOM);
            self.scene.draw(canvas, view);
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        let style = Style {
            tones: &self.tones,
            edges: match canvas.kind {
                Kind::First => Edges::Tones,
                _ => Edges::Forms(&self.shapes),
            },
            paper: [0.4, 0.75],
            print: 2.0,
            full: 0.75,
            dither: 0.5,
            edge: 0.16,
        };
        let night = self.night.style();
        let window = Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let (part, _) = window.mark(col, row);
                // Wedges cut the ship out of the sky.
                if part > 0.0 && part < 1.0 && canvas.kind == Kind::First && !grid.plain() {
                    let cell = mosaic::cell(grid, &window, col, row);
                    grid.set(col, row, cell);
                    continue;
                }
                if part <= 0.0 && canvas.kind == Kind::First {
                    self.night.land(grid, &window, col, row);
                    continue;
                }
                let style = if part > 0.0 { &style } else { &night };
                text::picture_cell(grid, &window, col, row, style);
            }
        }
        text::stars_beside(grid, canvas);
    }
}
