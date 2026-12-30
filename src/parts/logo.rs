//! The group's logo comes out of the white and goes into the dark. From
//! END/END.C by Psi; picture by Marvel.

use super::blast::{FORMS, TONES, draw_picture};
use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Image, Picture, WHITE};
use crate::glyphs::Set;
use crate::mosaic;
use crate::s3m::Score;
use crate::text::{self, Edges, Grid, Style, Window};

const LOOKS: [Look; 3] = [
    (
        Kind::First,
        "End logo: Mosaic, for a logo must be exact; it leaves as characters.",
    ),
    (
        Kind::Second,
        "End logo: characters by form and weight, as AAlib would show it.",
    ),
    (
        Kind::Blocks,
        "End logo: blocks, without the wedges on the slopes.",
    ),
];

const WHITE_TIME: f64 = 32.0 / FRAMES;
const FADE_IN: f64 = 128.0 / FRAMES;
pub const FADE_OUT: f64 = 64.0 / FRAMES;

pub struct Logo {
    picture: Image,
    tones: Set,
    shapes: Set,
    /// When it leaves: with the next mark in the music.
    leave: f64,
    gone: f32,
    /// Between the fades it stands still and is put into characters once.
    stands: bool,
    still: Option<Grid>,
    kind: Kind,
}

impl Logo {
    /// `begin`: when the part starts in the music.
    pub fn new(score: &Score, begin: f64) -> Self {
        Self {
            picture: Picture::load(include_bytes!("../../data/endlogo.pic")).rgb(),
            tones: Set::ramp(TONES),
            shapes: Set::new(FORMS),
            leave: score.time_of(28, 0) - begin,
            gone: 0.0,
            stands: false,
            still: None,
            kind: Kind::First,
        }
    }
}

impl Part for Logo {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        self.gone = ((time - self.leave) / FADE_OUT).clamp(0.0, 1.0) as f32;
        self.stands = time > WHITE_TIME + FADE_IN && time < self.leave;
        canvas.clear(BLACK);
        draw_picture(&self.picture, canvas);
        canvas.fade(WHITE, 1.0 - ((time - WHITE_TIME) / FADE_IN) as f32);
        canvas.fade(BLACK, self.gone);
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        if !self.stands {
            self.put(canvas, grid);
            return;
        }
        let same = |still: &Grid| {
            (still.cols, still.rows, still.colours, still.wedges)
                == (grid.cols, grid.rows, grid.colours, grid.wedges)
        };
        if !self.still.as_ref().is_some_and(same) || canvas.kind != self.kind {
            let mut still = Grid::new(grid.cols, grid.rows, grid.colours, grid.wedges);
            self.put(canvas, &mut still);
            (self.still, self.kind) = (Some(still), canvas.kind);
        }
        if let Some(still) = &self.still {
            grid.cells.copy_from_slice(&still.cells);
        }
    }
}

impl Logo {
    fn put(&self, canvas: &Canvas, grid: &mut Grid) {
        let style = Style {
            tones: &self.tones,
            edges: Edges::Forms(&self.shapes),
            paper: [0.35, 0.9],
            print: 0.75,
            full: 0.5,
            dither: 0.8,
            edge: 0.25,
        };
        let window = Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                // One cell after the other, here and there, turns into a character.
                let mixed = (col * 7919 + row * 104_729) ^ (col * row * 31);
                let turned = self.gone * 2.5 > (mixed % 97) as f32 / 97.0;
                if canvas.kind == Kind::Second || turned || grid.plain() {
                    text::picture_cell(grid, &window, col, row, &style);
                } else {
                    let cell = mosaic::cell(grid, &window, col, row);
                    grid.set(col, row, cell);
                }
            }
        }
    }
}
