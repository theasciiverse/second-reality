//! The explosion, and the title that comes out of its light. From
//! PAM/OUTTAA.C (Trug, Wildfire) and BEG/BEG.C; picture by Pixel.

use super::titles::{Horizon, Night};
use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{Canvas, Image, Picture, Rgb, View, WHITE, vga};
use crate::cells::Colours;
use crate::glyphs::Set;
use crate::mosaic;
use crate::scene::{BOTTOM, TOP};
use crate::text::{self, Edges, Grid, Style, Window};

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

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Explosion: characters by weight burst into the land, for fire is all light.",
    ),
    (
        Kind::Second,
        "Explosion: the same without colour, the way BB did it in 1997.",
    ),
    (
        Kind::Mosaic,
        "Explosion: Mosaic, blocks and wedges by form; fire turns to patches.",
    ),
    (
        Kind::Blocks,
        "Explosion: blocks, the picture of the first version.",
    ),
];

pub struct Blast {
    /// The canvas shows the film, not the title.
    film: bool,
    tones: Set,
    shapes: Set,
    palette: Vec<Rgb>,
    picture: Image,
    /// The film with the land brought out, and where there is fire or smoke.
    clear: Image,
    first: Image,
    fire: Vec<bool>,
    night: Night,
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
            clear: Image {
                w: 0,
                h: 0,
                px: Vec::new(),
            },
            first: Image {
                w: 0,
                h: 0,
                px: Vec::new(),
            },
            fire: Vec::new(),
            night: Night::new(),
            palette,
            tones: Set::ramp(TONES),
            shapes: Set::new(FORMS),
            film: false,
            done: 0,
            at: 0,
            title: title().rgb(),
            horizon: Horizon::new(&Picture::load(include_bytes!("../../data/horizon.pic"))),
        }
    }

    fn mark_fire(&self, canvas: &mut Canvas, view: View) {
        let [left, top] = view.at(0.0, 0.0);
        for y in 0..canvas.h {
            let v = (y as f32 + 0.5 - top) / view.sy;
            for x in 0..canvas.w {
                let u = (x as f32 + 0.5 - left) / view.sx;
                if (0.0..320.0).contains(&u) && (0.0..200.0).contains(&v) {
                    let at = v as usize * 320 + u as usize;
                    canvas.marks[y * canvas.w + x] = u16::from(self.fire[at]);
                }
            }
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
        if self.done == 1 {
            self.first = self.picture.clone();
        }
    }
}

pub const TONES: &str = " .-:~;+=ixoeaXw#8W@";
pub const FORMS: &str = "LJ7TFVY^v/\\|-_=~\"'`,.:;()<>[]MW#8";

/// The title: print on white paper.
pub fn print_style<'a>(tones: &'a Set, shapes: &'a Set) -> Style<'a> {
    Style {
        tones,
        edges: Edges::Forms(shapes),
        paper: [0.3, 0.7],
        print: 0.2,
        full: 0.6,
        dither: 1.0,
        edge: 0.2,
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
    canvas.paint(view, |[u, v]| Some(image.sample(u * sx, v * sy)));
}

impl Part for Blast {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(WHITE);
        self.film = false;
        let step = (time / STEP) as usize + 1;
        if step <= STEPS {
            let wanted = step.min(PICTURES);
            if wanted < self.done {
                (self.done, self.at) = (0, 0);
                self.picture.px.fill(self.palette[0]);
            }
            if self.done < wanted {
                while self.done < wanted {
                    self.next();
                }
                (self.clear, self.fire) = self.horizon.under(&self.picture, &self.first);
            }
            self.film = true;
            // The film has the borders of the ships' picture, but no stars.
            let view = canvas.view(TOP, BOTTOM);
            if canvas.kind == Kind::Blocks {
                place_picture(&self.picture, view, canvas);
            } else {
                place_picture(&self.clear, view, canvas);
                self.mark_fire(canvas, view);
            }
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

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        let colours = grid.colours;
        if canvas.kind == Kind::Second {
            grid.colours = Colours::None;
        }
        let mut style = print_style(&self.tones, &self.shapes);
        if self.film {
            // Fire and smoke have no edges, and fade into the white by themselves.
            (style.edges, style.print, style.paper) = (Edges::Tones, 2.0, [0.3, 1.0]);
        } else if canvas.kind == Kind::First && !grid.plain() {
            // The logo and the demon are too fine for letters.
            mosaic::picture(grid, canvas);
            return;
        }
        let window = Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                // The land stays what it was, and the fire breaks into it.
                if self.film && canvas.kind == Kind::First && window.mark(col, row).0 < 0.5 {
                    self.night.land(grid, &window, col, row);
                } else {
                    text::picture_cell(grid, &window, col, row, &style);
                }
            }
        }
        text::stars(grid, canvas);
        grid.colours = colours;
    }
}
