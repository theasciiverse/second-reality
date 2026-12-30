//! The parts of the demo. Each one draws itself for a time since its start,
//! in seconds, so the show can jump and pause; parts with a history of their
//! own replay it when the time goes back.

pub mod balls;
pub mod bars;
pub mod blast;
pub mod circles;
pub mod city;
pub mod credits;
pub mod cube;
pub mod ending;
pub mod forest;
pub mod glenz;
pub mod jelly;
pub mod lens;
pub mod logo;
pub mod mirror;
pub mod plasma;
pub mod scroller;
pub mod ships;
pub mod stars;
pub mod titles;
pub mod tunnel;
pub mod turning;
pub mod waves;

use crate::canvas::Canvas;
use crate::text::Grid;

/// The demo counts in pictures of the PC's screen.
pub const FRAMES: f64 = 70.0;

/// How a part is put into characters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// The part's own first and second technique.
    #[default]
    First,
    Second,
    /// Blocks, sextants and wedges by form.
    Mosaic,
    /// Two by two blocks, the first version of this program.
    Blocks,
}

/// A look a part can have, and one line that says what it is and why.
pub type Look = (Kind, &'static str);

pub trait Part {
    /// Draws the picture, in the shapes of the original. `canvas.kind` tells
    /// what will be made of it.
    fn draw(&mut self, time: f64, canvas: &mut Canvas);

    /// The looks that suit the part, the chosen one first.
    fn looks(&self) -> &'static [Look];

    /// Puts the picture into characters, for the first and second look.
    fn text(&mut self, canvas: &Canvas, grid: &mut Grid);
}

/// The demo's sine table: 1024 steps, 256 high.
pub fn sine(step: i32) -> i32 {
    let angle = f64::from(step & 1023) / 512.0 * std::f64::consts::PI;
    (angle.sin() * 256.0) as i32
}
