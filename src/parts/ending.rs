//! Not in the original: the light of the last picture fades and a card names
//! the demo.

use super::titles::{Built, Night, type_lines};
use super::{Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, WHITE};
use crate::font::{Font, Line};
use crate::text::{self, Grid};

pub const LENGTH: f64 = 9.0;
const FADE: f64 = 1.0;

const LINES: [Line; 3] = [
    ("Second Reality", 150.0),
    ("Future Crew", 200.0),
    ("1993", 240.0),
];
const BUILT: [Built; 3] = [
    Built::Letters("Second Reality"),
    Built::Letters("Future Crew"),
    Built::Letters("1993"),
];
const LOOKS: [Look; 3] = [
    (
        Kind::First,
        "End: every big letter is built of itself, as in the titles.",
    ),
    (
        Kind::Second,
        "End: plain type, the way a terminal writes by itself.",
    ),
    (
        Kind::Blocks,
        "End: blocks, the picture of the first version.",
    ),
];

pub struct Ending {
    strength: f32,
    night: Night,
    font: Font,
}

impl Ending {
    pub fn new() -> Self {
        Self {
            strength: 0.0,
            night: Night::new(),
            font: Font::new([[80, 84, 96], [140, 148, 168], [216, 220, 236]]),
        }
    }
}

impl Part for Ending {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(WHITE);
        canvas.fade(BLACK, (time / FADE) as f32);
        let strength = ((time - FADE) / FADE)
            .min((LENGTH - time) / FADE)
            .clamp(0.0, 1.0) as f32;
        self.strength = strength;
        if canvas.letters() {
            return;
        }
        let view = canvas.view(0.0, 200.0);
        self.font.draw(canvas, view, &LINES, strength);
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        text::blank(grid, canvas.px[0]);
        if canvas.kind == Kind::Second {
            type_lines(grid, &LINES, self.strength);
        } else {
            self.night.build(&self.font, grid, &BUILT, self.strength);
        }
    }
}
