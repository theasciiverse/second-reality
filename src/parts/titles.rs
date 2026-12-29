//! Cards on black, then the credits over a slow view of a moonlit horizon.
//! From ALKU/MAIN.C; picture by Marvel, music by Skaven, code by Wildfire.

use super::{FRAMES, Part};
use crate::canvas::{BLACK, Canvas, Image, Picture, Rgb};
use crate::font::{Font, Line};
use crate::s3m::Score;
use crate::scene::{BOTTOM, TOP};

const FADE: f64 = 64.0 / FRAMES;
const CARD: f64 = 300.0 / FRAMES;
/// Pictures per pixel of the slow scroll.
const SLOWNESS: f64 = 9.0;
const PICTURE_FADE: f64 = 128.0 / FRAMES;
/// The credits stand for 30 steps of the scroll.
const CREDIT: f64 = 30.0 * SLOWNESS / FRAMES;

const CARDS: [&[Line]; 2] = [
    &[("A", 120.0), ("Future Crew", 160.0), ("Production", 200.0)],
    &[("First Presented", 160.0), ("at Assembly 93", 200.0)],
];
const CREDITS: [&[Line]; 4] = [
    &[("Graphics", 150.0), ("Marvel", 190.0), ("Pixel", 230.0)],
    &[
        ("Music", 150.0),
        ("Purple Motion", 190.0),
        ("Skaven", 230.0),
    ],
    &[
        ("Code", 130.0),
        ("Psi", 170.0),
        ("Trug", 210.0),
        ("Wildfire", 248.0),
    ],
    &[
        ("Additional Design", 150.0),
        ("Abyss", 190.0),
        ("Gore", 230.0),
    ],
];

pub struct Titles {
    horizon: Horizon,
    font: Font,
    cards: [f64; 2],
    scroll: f64,
    credits: [f64; 4],
}

impl Titles {
    pub fn new(score: &Score) -> Self {
        let picture = Picture::load(include_bytes!("../../data/horizon.pic"));
        Self {
            font: Font::new([1, 2, 3].map(|i| picture.colour(i))),
            horizon: Horizon::new(&picture),
            cards: [score.time_of(2, 1), score.time_of(3, 1)],
            scroll: score.time_of(4, 48),
            credits: [5, 6, 7, 8].map(|order| score.time_of(order, 48)),
        }
    }
}

/// Strength of a text that comes in at `start` and stands for `hold` seconds.
fn strength(time: f64, start: f64, hold: f64) -> f32 {
    let t = time - start;
    let part = if t < FADE + hold {
        t / FADE
    } else {
        1.0 - (t - FADE - hold) / FADE
    };
    part.clamp(0.0, 1.0) as f32
}

impl Part for Titles {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let view = canvas.view(TOP, BOTTOM);
        let t = time - self.scroll;
        if t >= 0.0 {
            let x0 = (t * FRAMES / SLOWNESS).min(320.0) as f32;
            self.horizon.draw(canvas, x0);
            canvas.fade(BLACK, 1.0 - (t / PICTURE_FADE) as f32);
        }
        for (lines, start) in CARDS.iter().zip(self.cards) {
            self.font
                .draw(canvas, view, lines, strength(time, start, CARD));
        }
        for (lines, start) in CREDITS.iter().zip(self.credits) {
            self.font
                .draw(canvas, view, lines, strength(time, start, CREDIT));
        }
    }
}

/// The view of the horizon, with its stars kept apart: a star is one pixel of
/// the original and would vanish between the blocks.
pub struct Horizon {
    land: Image,
    stars: Vec<(f32, f32, Rgb)>,
}

/// The sky ends above this line of the picture, and a star is this much
/// brighter than the sky.
const SKY: usize = 100;
const STAR: i32 = 24;

impl Horizon {
    pub fn new(picture: &Picture) -> Self {
        let mut land = picture.rgb();
        let mut stars = Vec::new();
        let sum = |rgb: Rgb| rgb.iter().map(|v| i32::from(*v)).sum::<i32>() / 3;
        for y in 0..SKY {
            for x in 1..land.w - 1 {
                let at = y * land.w + x;
                let (before, here, after) = (land.px[at - 1], land.px[at], land.px[at + 1]);
                if sum(here) >= sum(before) + STAR && sum(here) >= sum(after) + STAR {
                    stars.push((x as f32 + 0.5, y as f32 + 0.5, here));
                    land.px[at] = before;
                }
            }
        }
        Self { land, stars }
    }

    /// Shows 320 columns from column `x0`.
    pub fn draw(&self, canvas: &mut Canvas, x0: f32) {
        let view = canvas.view(TOP, BOTTOM);
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let [u, v] = view.back(x, y);
                if (0.0..320.0).contains(&u) && (TOP..BOTTOM).contains(&v) {
                    canvas.px[y * canvas.w + x] = self.land.sample(x0 + u, v - TOP);
                }
            }
        }
        self.draw_stars(canvas, x0, 255);
    }

    /// Lights the stars where the picture is no brighter than `limit`.
    pub fn draw_stars(&self, canvas: &mut Canvas, x0: f32, limit: u8) {
        let view = canvas.view(TOP, BOTTOM);
        // Every star fills one block, a quarter of a cell. The fewer blocks
        // there are, the fewer of the faint stars find a place.
        let (wide, high) = (canvas.w / canvas.cols / 2, canvas.h / canvas.rows / 2);
        let faintest = wide as f32 / view.sx * 32.0;
        for (x, y, colour) in &self.stars {
            let u = x - x0;
            if !(0.0..320.0).contains(&u) || f32::from(colour[1]) < faintest {
                continue;
            }
            let [x, y] = view.at(u, y + TOP);
            if x < 0.0 || y < 0.0 || x as usize >= canvas.w || y as usize >= canvas.h {
                continue;
            }
            let (left, top) = (x as usize / wide * wide, y as usize / high * high);
            for y in top..top + high {
                for px in &mut canvas.px[y * canvas.w + left..][..wide] {
                    if px.iter().any(|value| *value > limit) {
                        continue;
                    }
                    for (value, star) in px.iter_mut().zip(colour) {
                        *value = (*value).max((u16::from(*star) * 4 / 5) as u8);
                    }
                }
            }
        }
    }
}
