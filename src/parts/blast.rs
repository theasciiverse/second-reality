//! The explosion, and the title that comes out of its light. From
//! PAM/OUTTAA.C (Trug, Wildfire) and BEG/BEG.C; picture by Pixel.

use super::titles::Horizon;
use super::{FRAMES, Part};
use crate::canvas::{Canvas, Image, Picture, Rgb, View, WHITE, vga};
use crate::scene::{BOTTOM, TOP};

const STEP: f64 = 4.0 / FRAMES;
const STEPS: usize = 45;
const PICTURES: usize = 40;
/// How white the screen is at each step, of 64.
const GLARE: [u8; STEPS + 1] = [
    63, 32, 16, 8, 4, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
    2, 4, 6, 9, 14, 20, 28, 37, 46, 56, 63, 63, 63, 63, 63,
];
const WHITE_TIME: f64 = 32.0 / FRAMES;
const FADE: f64 = 128.0 / FRAMES;
/// Seconds from the blast to the finished title.
pub const LENGTH: f64 = STEPS as f64 * STEP + WHITE_TIME + FADE;

pub struct Blast {
    palette: Vec<Rgb>,
    picture: Image,
    done: usize,
    at: usize,
    title: Image,
    horizon: Horizon,
}

const FILM: &[u8] = include_bytes!("../../data/blast.ani");

impl Blast {
    pub fn new() -> Self {
        let palette = include_bytes!("../../data/blast.pal")
            .as_chunks::<3>()
            .0
            .iter()
            .map(|rgb| rgb.map(|v| vga(i32::from(v))))
            .collect::<Vec<Rgb>>();
        Self {
            picture: Image {
                w: 320,
                h: 200,
                px: vec![palette[0]; 64_000],
            },
            palette,
            done: 0,
            at: 0,
            title: title().rgb(),
            horizon: Horizon::new(&Picture::load(include_bytes!("../../data/horizon.pic"))),
        }
    }

    /// Applies the changes of the next picture of the film.
    fn next(&mut self) {
        let mut place = 0;
        loop {
            let count = FILM[self.at] as i8;
            self.at += 1;
            match count {
                0 => break,
                1.. => {
                    let colour = self.palette[usize::from(FILM[self.at])];
                    self.at += 1;
                    let end = (place + count as usize).min(self.picture.px.len());
                    self.picture.px[place.min(end)..end].fill(colour);
                    place = end;
                }
                _ => place += usize::from(count.unsigned_abs()),
            }
        }
        self.at = self.at.next_multiple_of(16);
        self.done += 1;
    }
}

pub fn title() -> Picture {
    Picture::load(include_bytes!("../../data/title.pic"))
}

/// Shows a full-screen picture; its border's colours fill a wider window.
pub fn draw_picture(image: &Image, canvas: &mut Canvas) {
    place_picture(image, canvas.view(0.0, 200.0), canvas);
}

fn place_picture(image: &Image, view: View, canvas: &mut Canvas) {
    let (sx, sy) = (image.w as f32 / 320.0, image.h as f32 / 200.0);
    for y in 0..canvas.h {
        for x in 0..canvas.w {
            let [u, v] = view.back(x, y);
            canvas.px[y * canvas.w + x] = image.sample(u * sx, v * sy);
        }
    }
}

impl Part for Blast {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(WHITE);
        let step = (time / STEP) as usize + 1;
        if step <= STEPS {
            let wanted = step.min(PICTURES);
            if wanted < self.done {
                (self.done, self.at) = (0, 0);
                self.picture.px.fill(self.palette[0]);
            }
            while self.done < wanted {
                self.next();
            }
            // The film has the borders of the ships' picture, but no stars.
            place_picture(&self.picture, canvas.view(TOP, BOTTOM), canvas);
            self.horizon.draw_stars(canvas, 320.0, 24);
            canvas.fade(WHITE, f32::from(GLARE[step]) / 64.0);
            return;
        }
        let t = time - STEPS as f64 * STEP - WHITE_TIME;
        if t > 0.0 {
            draw_picture(&self.title, canvas);
            canvas.fade(WHITE, 1.0 - (t / FADE) as f32);
        }
    }
}
