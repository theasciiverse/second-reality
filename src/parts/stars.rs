//! The part one had to find: more and more stars, and a few words. From
//! DDSTARS/STARS.ASM by Psi.

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Rgb, WHITE, vga};
use crate::text::{self, Grid};

const LOOKS: [Look; 2] = [
    (
        Kind::First,
        "Hidden part: Braille for faint stars, characters for close ones.",
    ),
    (
        Kind::Second,
        "Hidden part: fewer stars, and a character for each.",
    ),
];

/// Pictures until the second page has sunk again.
const LENGTH: i32 = 4700;
/// Pictures that are ready before the first one is shown.
const BEFORE: i32 = 100;
/// The sky is a ring of this many pictures: stars are added to them and never
/// taken away, so there are more with every round.
const PAGES: usize = 64;
/// The lower half shows the ring this much later, upside down.
const LATER: usize = 32;
/// The stars added in a round land once more, this much later.
const AGAIN: usize = 17;
const FEW: usize = 512;
const MANY: usize = 1024;
/// When adding stops, and goes on with many.
const PAUSE: i32 = 900;
const MORE: i32 = 1200;
/// Stars come in one after the other, again from here on.
const ANEW: i32 = 1500;

/// Letters of a page come up out of a line and sink into it.
const TEXTS: [(i32, &[&str]); 2] = [
    (
        1200,
        &[
            "A hidden part? No, just an experiment",
            "we left out.... Looks familiar? Well, it",
            "should (in case you watch Amiga demos",
            "as well). Since it's so hard to think what",
            "to say here, let's tell you the reasons why....",
        ],
    ),
    (
        3200,
        &[
            "the demo was late:",
            "1) The FC tradition of finishing projects",
            "   just a very little bit late",
            "2) Trying to get too many things done",
            "   at once",
            "3) And of course being lazy....",
        ],
    ),
];
const WAIT: i32 = 256;
const RISE: i32 = 99;
const STAY: i32 = 1500;

#[derive(Clone, Copy)]
struct Star {
    x: i32,
    y: i32,
    far: u8,
}

/// One picture of the ring: how light every dot is, 0 to 3, and the stars
/// that are very close.
#[derive(Clone, Default)]
struct Page {
    dots: Vec<u8>,
    close: Vec<(u16, u16, u8)>,
}

struct Sky {
    /// Dots across and in the upper half, and the share of the stars shown.
    wide: usize,
    high: usize,
    share: usize,
    scale: f32,
    stars: Vec<Star>,
    seed: u32,
    pages: Vec<Page>,
    page: usize,
    waiting: i32,
    done: i32,
}

/// Of 64 stars, so many are shown where dots are as many as in 1993.
const SHARES: usize = 64;

impl Sky {
    fn new(wide: usize, high: usize, share: usize, scale: f32) -> Self {
        let mut sky = Self {
            wide,
            high,
            share,
            scale,
            stars: Vec::new(),
            seed: 0,
            pages: vec![
                Page {
                    dots: vec![0; wide * high],
                    close: Vec::new(),
                };
                PAGES
            ],
            page: 0,
            waiting: FEW as i32,
            done: 0,
        };
        for i in 0..MANY {
            let far = (MANY - i) as u8;
            let far = far.wrapping_sub(1);
            let (x, y) = (sky.random(), sky.random());
            sky.stars.push(Star { x, y, far });
        }
        for _ in 0..BEFORE {
            sky.page = (sky.page + 1) % PAGES;
            sky.add(FEW, false);
        }
        sky
    }

    /// The original's own random numbers, -512 to 511.
    fn random(&mut self) -> i32 {
        self.seed = self.seed.wrapping_mul(0x343fd).wrapping_add(0x26_9ec3);
        (self.seed >> 16 & 1023) as i32 - 512
    }

    fn step(&mut self) {
        self.done += 1;
        if self.done == ANEW {
            self.waiting = MANY as i32;
        }
        self.page = (self.page + 1) % PAGES;
        if self.done <= PAUSE {
            self.add(FEW, false);
        } else if self.done > MORE {
            self.add(MANY, true);
        }
    }

    /// Moves `count` stars and adds them to the picture.
    fn add(&mut self, count: usize, again: bool) {
        self.waiting = (self.waiting - if again { 4 } else { 1 }).max(0);
        for i in 0..count {
            let star = self.stars[i];
            if star.far < 2 {
                let (x, y) = (self.random(), self.random());
                let far = star.far.wrapping_sub(2);
                self.stars[i] = Star { x, y, far };
                continue;
            }
            let far = star.far - 2;
            self.stars[i].far = far;
            if ((count - i) as i32) < self.waiting || i % SHARES >= self.share {
                continue;
            }
            let away = (150 + 4 * i32::from(far)) as f32;
            let y = (star.y * 216) as f32 / away + 100.0;
            let x = (star.x * 288) as f32 / away;
            let x = x * self.scale + self.wide as f32 / 2.0;
            let y = y / 100.0 * self.high as f32;
            if x < 0.0 || y < 0.0 || x as usize >= self.wide || y as usize >= self.high {
                continue;
            }
            let (x, y) = (x as usize, y as usize);
            let light = match far {
                180.. => 1,
                110.. => 2,
                _ => 3,
            };
            let later = again.then_some((self.page + AGAIN) % PAGES);
            for page in [Some(self.page), later].into_iter().flatten() {
                let page = &mut self.pages[page];
                let dot = &mut page.dots[y * self.wide + x];
                *dot = (*dot).max(light);
                if far < 60 && !again {
                    page.close.push((x as u16, y as u16, far));
                }
            }
        }
    }
}

pub struct Stars {
    sky: Option<Sky>,
    frame: i32,
}

impl Stars {
    pub fn new() -> Self {
        Self {
            sky: None,
            frame: 0,
        }
    }

    pub fn length() -> f64 {
        f64::from(LENGTH) / FRAMES
    }

    /// The page of text on screen and how much of it is up, 0 to 1.
    fn words(&self) -> Option<(&'static [&'static str], f32)> {
        TEXTS.iter().find_map(|(start, lines)| {
            let since = self.frame - start;
            let up = (since - WAIT).min(STAY - since).min(RISE);
            (since >= 0 && up > 0).then_some((*lines, up as f32 / RISE as f32))
        })
    }
}

fn colour(light: u8) -> Rgb {
    let rgb = match light {
        1 => [17, 21, 26],
        2 => [25, 32, 38],
        _ => [42, 53, 63],
    };
    // A dot is smaller than a pixel of its time.
    rgb.map(|v| vga(((v as f32 / 63.0).powf(0.7) * 63.0) as i32))
}

impl Part for Stars {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        self.frame = ((time * FRAMES + 0.001) as i32).min(LENGTH);
        let (wide, high) = (canvas.cols * 2, canvas.rows * 2);
        // As dense as in 1993 or a little less, so that the late sky does not
        // fill every dot; a character needs more room than a dot.
        let share = (wide * high * 2 * SHARES * 2 / 3 / 64_000).clamp(1, SHARES);
        let share = if canvas.kind == Kind::Second {
            (share / 8).max(1)
        } else {
            share
        };
        let scale = canvas.view(0.0, 200.0).sx / (canvas.cell().0 as f32 / 2.0);
        let frame = self.frame;
        let fits =
            |sky: &Sky| (sky.wide, sky.high, sky.share) == (wide, high, share) && sky.done <= frame;
        if !self.sky.as_ref().is_some_and(fits) {
            self.sky = Some(Sky::new(wide, high, share, scale));
        }
        if let Some(sky) = &mut self.sky {
            while sky.done < frame {
                sky.step();
            }
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        text::blank(grid, BLACK);
        let Some(sky) = &self.sky else { return };
        let fade = (self.frame as f32 / 32.0).min(1.0)
            * ((LENGTH - self.frame) as f32 / 64.0).clamp(0.0, 1.0);
        let shown = |rgb: Rgb| rgb.map(|v| (f32::from(v) * fade) as u8);
        let (above, below) = (&sky.pages[sky.page], &sky.pages[(sky.page + LATER) % PAGES]);
        let light = |x: usize, y: usize| {
            if y < sky.high {
                above.dots[y * sky.wide + x]
            } else {
                below.dots[(2 * sky.high - 1 - y) * sky.wide + x]
            }
        };
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let (mut bits, mut most, mut place) = (0, 0, 0);
                for i in 0..8 {
                    let dot = light(col * 2 + i % 2, row * 4 + i / 2);
                    if dot > 0 {
                        bits |= text::DOTS[i];
                        if dot > most {
                            (most, place) = (dot, i / 2);
                        }
                    }
                }
                if bits == 0 {
                    continue;
                }
                let glyph = if canvas.kind == Kind::First {
                    char::from_u32(0x2800 + bits).unwrap_or(' ')
                } else {
                    match most {
                        3 => '*',
                        2 => '+',
                        _ => ['\'', '·', '·', '.'][place],
                    }
                };
                grid.light(col, row, glyph, shown(colour(most)));
            }
        }
        for (page, over) in [(above, false), (below, true)] {
            for (x, y, far) in &page.close {
                let y = usize::from(*y);
                let y = if over { 2 * sky.high - 1 - y } else { y };
                let glyph = if *far < 30 { '*' } else { '+' };
                let ink = if *far < 30 { WHITE } else { colour(3) };
                grid.light(usize::from(*x) / 2, y / 4, glyph, shown(ink));
            }
        }
        if let Some((lines, up)) = self.words() {
            words(grid, lines, up);
        }
    }
}

/// The page comes up behind the edge under its last line.
fn words(grid: &mut Grid, lines: &[&str], up: f32) {
    let pitch = if grid.rows >= lines.len() * 2 + 4 {
        2
    } else {
        1
    };
    let block = lines.len() * pitch + 1;
    let bottom = (grid.rows + block) / 2;
    let hidden = ((1.0 - up) * block as f32).round() as usize;
    let wide = lines.iter().map(|line| line.len()).max().unwrap_or(0);
    let left = grid.cols.saturating_sub(wide) / 2;
    let top = (grid.rows.saturating_sub(block)) / 2 + hidden;
    for (i, row) in (top..bottom.min(grid.rows)).enumerate() {
        // The words have a dark place of their own among the stars.
        for col in left.saturating_sub(2)..(left + wide + 2).min(grid.cols) {
            grid.cells[row * grid.cols + col] = text::EMPTY;
        }
        if i % pitch != pitch - 1 {
            continue;
        }
        let Some(line) = lines.get(i / pitch) else {
            continue;
        };
        for (n, glyph) in line.chars().enumerate() {
            if glyph != ' ' && left + n < grid.cols {
                grid.light(left + n, row, glyph, [186, 206, 246]);
            }
        }
    }
}
