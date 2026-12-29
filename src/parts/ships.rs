//! Three ships fly over the horizon. From VISU/C/U2A.C by Psi.

use super::titles::Horizon;
use super::{FRAMES, Part};
use crate::canvas::{BLACK, Canvas, Picture};
use crate::scene::{BOTTOM, Scene, TOP};

pub struct Ships {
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
            length: scene.length(),
            scene,
            horizon: Horizon::new(&Picture::load(include_bytes!("../../data/horizon.pic"))),
        }
    }
}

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
}
