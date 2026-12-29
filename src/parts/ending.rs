//! Not in the original: the light of the last picture fades and a card names
//! the demo.

use super::Part;
use crate::canvas::{BLACK, Canvas, WHITE};
use crate::font::Font;

pub const LENGTH: f64 = 9.0;
const FADE: f64 = 1.0;

pub struct Ending {
    font: Font,
}

impl Ending {
    pub fn new() -> Self {
        Self {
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
            .clamp(0.0, 1.0);
        let view = canvas.view(0.0, 200.0);
        self.font.draw(
            canvas,
            view,
            &[
                ("Second Reality", 150.0),
                ("Future Crew", 200.0),
                ("1993", 240.0),
            ],
            strength as f32,
        );
    }
}
