//! The flight through the city. From VISU/C/U2E.C by Psi.

use super::{FRAMES, Part};
use crate::canvas::{BLACK, Canvas, WHITE, blend};
use crate::s3m::Score;
use crate::scene::{BOTTOM, Scene, TOP};

/// The recording runs at half the screen's speed.
const SPEED: f64 = FRAMES / 2.0;
const TO_WHITE: f64 = 33.0;
const HOLD: f64 = 32.0;
const FADE_OUT: f64 = 16.0;

pub struct City {
    scene: Scene,
    frames: usize,
    start: f64,
}

macro_rules! objects {
    ($($name:literal)*) => { [$(include_bytes!(concat!("../../data/city/", $name)).as_slice()),*] };
}

impl City {
    pub fn new(score: &Score) -> Self {
        let mut scene = Scene::new(
            include_bytes!("../../data/city/00m"),
            &objects!(
                "001" "002" "003" "004" "005" "006" "007" "008" "009" "010" "011" "012" "013" "014"
                "015" "016" "017" "018" "019" "020" "021" "022" "023" "024" "025" "026" "027" "028"
                "029" "030" "031" "032" "033" "034" "035" "036" "037" "038" "039" "040" "041" "042"
            ),
            include_bytes!("../../data/city/0ab"),
            true,
        );
        Self {
            frames: scene.length(),
            scene,
            start: score.time_of(19, 0),
        }
    }

    pub fn length(&self) -> f64 {
        self.start + self.frames as f64 / SPEED + FADE_OUT / FRAMES
    }
}

impl Part for City {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        let view = canvas.view(TOP, BOTTOM);
        if time < self.start {
            // White light, then a white window between black borders.
            let picture = time * FRAMES;
            let light = (picture / TO_WHITE).min(1.0) as f32;
            let border = ((picture - TO_WHITE - HOLD) / TO_WHITE).max(0.0) as f32;
            canvas.clear(blend(blend(BLACK, WHITE, light), BLACK, border));
            if border > 0.0 {
                fill_window(canvas, view);
            }
            return;
        }
        canvas.clear(BLACK);
        let frame = (time - self.start) * SPEED;
        self.scene
            .seek((frame as usize).min(self.frames.saturating_sub(1)));
        self.scene.draw(canvas, view);
        canvas.fade(
            WHITE,
            ((frame - self.frames as f64) * 2.0 / FADE_OUT) as f32,
        );
    }
}

fn fill_window(canvas: &mut Canvas, view: crate::canvas::View) {
    let (from, to) = (view.at(0.0, TOP), view.at(320.0, BOTTOM));
    for y in from[1].max(0.0) as usize..(to[1] as usize).min(canvas.h) {
        for x in from[0].max(0.0) as usize..(to[0] as usize).min(canvas.w) {
            canvas.px[y * canvas.w + x] = WHITE;
        }
    }
}
