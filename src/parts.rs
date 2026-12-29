//! The parts of the demo. Each one draws itself for a time since its start,
//! in seconds, so the show can jump and pause; parts with a history of their
//! own replay it when the time goes back.

pub mod blast;
pub mod city;
pub mod cube;
pub mod ending;
pub mod glenz;
pub mod plasma;
pub mod ships;
pub mod titles;
pub mod tunnel;

use crate::canvas::Canvas;

/// The demo counts in pictures of the PC's screen.
pub const FRAMES: f64 = 70.0;

pub trait Part {
    fn draw(&mut self, time: f64, canvas: &mut Canvas);
}

/// The demo's sine table: 1024 steps, 256 high.
pub fn sine(step: i32) -> i32 {
    let angle = f64::from(step & 1023) / 512.0 * std::f64::consts::PI;
    (angle.sin() * 256.0) as i32
}
