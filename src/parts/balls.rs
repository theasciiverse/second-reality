//! 512 balls that fall, dance, spread and boil over a dark floor. From
//! DOTS/MAIN.C and ASM.ASM by Psi.

use super::{FRAMES, Kind, Look, Part, sine};
use crate::canvas::{BLACK, Canvas, Rgb, WHITE, blend, vga};
use crate::text::{self, Cell, Grid};

const LOOKS: [Look; 3] = [
    (
        Kind::First,
        "Vector balls: Braille for the balls, shades on the floor for their shadows.",
    ),
    (
        Kind::Second,
        "Vector balls: a character for every ball, the larger the closer it is.",
    ),
    (
        Kind::Blocks,
        "Vector balls: blocks, which make the balls square and few.",
    ),
];

/// Pictures in which the floor comes in, before the first ball moves.
const FADE_IN: usize = 130;
/// Pictures of the dance.
const DANCE: usize = 2450;
const BALLS: usize = 512;
/// What every ball does until these pictures: a loop, a ring that rises, a
/// spiral, a cloud; then all goes white and black.
const LOOP: i32 = 500;
const RING: i32 = 900;
const SPIRAL: i32 = 1700;
const CLOUD: i32 = 2360;
const TO_WHITE: i32 = 2400;
const FLOOR: i32 = 8105;
/// How much of its speed a ball keeps when it bounces, of 16.
const BOUNCE: i32 = 13;
/// The floor begins at this line of 200.
const HORIZON: f32 = 100.0;

#[derive(Clone, Copy, Default)]
struct Ball {
    x: i32,
    y: i32,
    z: i32,
    speed: i32,
}

/// A ball on screen: its place in the original's coordinates, its shadow's
/// line and how close it is, 0 to 15.
#[derive(Clone, Copy)]
struct Seen {
    x: f32,
    y: Option<f32>,
    shadow: f32,
    near: usize,
}

/// The random numbers of the original's compiler.
struct Random(u32);

impl Random {
    fn next(&mut self) -> i32 {
        self.0 = self.0.wrapping_mul(214_013).wrapping_add(2_531_011);
        (self.0 >> 16 & 0x7fff) as i32
    }
}

struct Dance {
    balls: Vec<Ball>,
    order: Vec<usize>,
    random: Random,
    seen: Vec<Seen>,
    done: usize,
    drop: i32,
    gravity: i32,
    /// Pictures since the first or second scene began.
    beat: i32,
    turn: i32,
    swing: i32,
    spin: i32,
}

impl Dance {
    fn new() -> Self {
        let mut random = Random(1);
        let mut order: Vec<usize> = (0..BALLS).collect();
        for _ in 0..500 {
            let (a, b) = (random.next() as usize, random.next() as usize);
            order.swap(a % BALLS, b % BALLS);
        }
        // The original also shuffles the balls, which are all the same.
        for _ in 0..1000 {
            random.next();
        }
        let drop = 22_000;
        let ball = Ball {
            y: 2560 - drop,
            ..Ball::default()
        };
        Self {
            balls: vec![ball; BALLS],
            order,
            random,
            seen: Vec::new(),
            done: 0,
            drop,
            gravity: 3,
            beat: 0,
            turn: 0,
            swing: 0,
            spin: -64,
        }
    }

    /// One picture: one ball is thrown anew, all of them fall.
    fn step(&mut self) {
        let ball = &mut self.balls[self.order[self.done % BALLS]];
        self.done += 1;
        let frame = self.done as i32;
        if frame == LOOP {
            self.beat = 0;
        }
        let f = self.beat;
        let cosine = |step: i32| sine(step + 256);
        if frame < LOOP {
            *ball = Ball {
                x: sine(f * 11) * 40,
                y: cosine(f * 13) * 10 - self.drop,
                z: sine(f * 17) * 40,
                speed: 0,
            };
        } else if frame < RING {
            *ball = Ball {
                x: cosine(f * 15) * 55,
                y: self.drop,
                z: sine(f * 15) * 55,
                speed: -260,
            };
        } else if frame < SPIRAL {
            let wide = sine(frame) / 8;
            *ball = Ball {
                x: cosine(f * 66) * wide,
                y: 8000,
                z: sine(f * 66) * wide,
                speed: -300,
            };
        } else if frame < CLOUD {
            *ball = Ball {
                x: self.random.next() - 16_384,
                y: 8000 - self.random.next() / 2,
                z: self.random.next() - 16_384,
                speed: 0,
            };
            if frame > 1900 && frame & 31 == 0 && self.gravity > 0 {
                self.gravity -= 1;
            }
        }
        if self.drop > 4000 {
            self.drop -= 100;
        }
        let (sin, cos) = (sine(self.turn) * 64, cosine(self.turn) * 64);
        self.swing += 2;
        if frame > 1900 {
            self.turn += self.spin / 64;
            self.spin -= 1;
        } else {
            self.turn = sine(self.swing);
        }
        self.beat += 1;
        self.fall(sin, cos);
    }

    /// Moves all balls and sees them from the front.
    fn fall(&mut self, sin: i32, cos: i32) {
        self.seen.clear();
        for ball in &mut self.balls {
            let away = ((ball.z * cos) >> 16) - ((ball.x * sin) >> 16) + 9000;
            let across = (ball.x * cos + ball.z * sin) >> 8;
            let x = (across + (across >> 3)) as f32 / away as f32 + 160.0;
            // A ball beside the screen waits, as in the original.
            if !(0.0..320.0).contains(&x) {
                continue;
            }
            ball.speed += self.gravity;
            ball.y += ball.speed;
            if ball.y >= FLOOR {
                ball.speed = (-ball.speed * BOUNCE) >> 4;
                ball.y += ball.speed;
            }
            let y = (ball.y * 64) as f32 / away as f32 + 100.0;
            let depth = ((away >> 8) - 31) * 3 / 4 + 8;
            self.seen.push(Seen {
                x,
                y: (0.0..200.0).contains(&y).then_some(y),
                shadow: 524_288.0 / away as f32 + 100.0,
                near: (15 - depth.clamp(0, 15)) as usize,
            });
        }
        // Far ones first.
        self.seen.sort_by_key(|ball| ball.near);
    }
}

pub struct Balls {
    dance: Dance,
    /// The light all goes into, and how far.
    fade: (Rgb, f32),
}

impl Balls {
    pub fn new() -> Self {
        Self {
            dance: Dance::new(),
            fade: (BLACK, 1.0),
        }
    }

    /// A ball's colour, from its dark rim to its light.
    fn colour(near: usize) -> Rgb {
        let light = 100 + near as i32 * 9;
        // A ball has a few dots only: they take its lightest colour.
        [16, 55 * light / 180, 60 * light / 180].map(vga)
    }

    /// The floor's grey at a line of the original, a little lighter than in
    /// 1993: the shadows need it.
    fn floor(line: f32) -> Rgb {
        if line < HORIZON {
            return BLACK;
        }
        let light = 64.0 - 256.0 / (line - HORIZON + 4.0);
        [(light * light / 64.0 * 1.1) as u8; 3]
    }

    fn faded(&self, rgb: Rgb) -> Rgb {
        blend(rgb, self.fade.0, self.fade.1)
    }

    fn blocks(&self, canvas: &mut Canvas) {
        let view = canvas.view(0.0, 200.0);
        let (wide, high) = (canvas.w / canvas.cols / 2, canvas.h / canvas.rows / 2);
        for y in 0..canvas.h {
            let colour = Self::floor(view.back(0, y)[1]);
            canvas.px[y * canvas.w..][..canvas.w].fill(colour);
        }
        let mut dot = |x: f32, y: f32, colour: Rgb| {
            let [x, y] = view.at(x, y);
            if x < 0.0 || y < 0.0 || x as usize >= canvas.w || y as usize >= canvas.h {
                return;
            }
            let (left, top) = (x as usize / wide * wide, y as usize / high * high);
            for line in top..top + high {
                canvas.px[line * canvas.w + left..][..wide].fill(colour);
            }
        };
        for ball in &self.dance.seen {
            dot(ball.x, ball.shadow, BLACK);
        }
        for ball in &self.dance.seen {
            if let Some(y) = ball.y {
                dot(ball.x, y, Self::colour(ball.near));
            }
        }
        canvas.fade(self.fade.0, self.fade.1);
    }

    fn ink(&self, grid: &Grid, near: usize) -> Rgb {
        if grid.plain() {
            return match near {
                ..6 => text::DIM,
                6..10 => text::NORMAL,
                _ => text::BOLD,
            };
        }
        self.faded(Self::colour(near))
    }

    fn dots(&self, canvas: &Canvas, grid: &mut Grid) {
        let view = canvas.view(0.0, 200.0);
        let (wide, high) = canvas.cell();
        // A ball is four pixels of the original wide and three high.
        let dot = wide as f32 / 2.0;
        let size = (3.5 * view.sx / dot).round().max(1.0) as i32;
        let mut bits = vec![(0u32, 0usize); grid.cols * grid.rows];
        for ball in &self.dance.seen {
            let Some(y) = ball.y else { continue };
            let [x, y] = view.at(ball.x, y);
            let (left, top) = ((x / dot) as i32 - size / 2, (y / dot) as i32 - size / 2);
            for (x, y) in (0..size * size).map(|i| (left + i % size, top + i / size)) {
                if x < 0 || y < 0 || x as usize >= grid.cols * 2 || y as usize >= grid.rows * 4 {
                    continue;
                }
                let (x, y) = (x as usize, y as usize);
                let cell = &mut bits[y / 4 * grid.cols + x / 2];
                cell.0 |= text::DOTS[y % 4 * 2 + x % 2];
                cell.1 = cell.1.max(ball.near);
            }
        }
        debug_assert_eq!(high, wide * 2);
        for (i, (bits, near)) in bits.into_iter().enumerate() {
            if bits != 0 {
                let glyph = char::from_u32(0x2800 + bits).unwrap_or(' ');
                let ink = self.ink(grid, near);
                let paper = grid.cells[i].paper;
                grid.cells[i] = Cell { glyph, ink, paper };
            }
        }
    }
}

impl Part for Balls {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        let frame = (time * FRAMES + 0.001) as usize;
        let wanted = frame.saturating_sub(FADE_IN).min(DANCE);
        if wanted < self.dance.done {
            self.dance = Dance::new();
        }
        while self.dance.done < wanted {
            self.dance.step();
        }
        let done = wanted as i32;
        self.fade = if done == 0 {
            (BLACK, 1.0 - frame as f32 / FADE_IN as f32)
        } else if done < TO_WHITE {
            (WHITE, (done - CLOUD).max(0) as f32 / 21.0)
        } else {
            (blend(WHITE, BLACK, (done - TO_WHITE) as f32 / 32.0), 1.0)
        };
        canvas.clear(BLACK);
        if canvas.kind == Kind::Blocks {
            self.blocks(canvas);
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        let view = canvas.view(0.0, 200.0);
        let (wide, high) = canvas.cell();
        let plain = grid.plain();
        for row in 0..grid.rows {
            let line = view.back(0, row * high + high / 2)[1];
            let paper = if plain && self.fade.0 == WHITE && self.fade.1 > 0.5 {
                WHITE
            } else if plain {
                BLACK
            } else {
                self.faded(Self::floor(line))
            };
            for col in 0..grid.cols {
                let (glyph, ink) = (' ', WHITE);
                grid.set(col, row, Cell { glyph, ink, paper });
            }
        }
        if self.fade.1 >= 1.0 {
            return;
        }
        let place = |x: f32, y: f32| {
            let [x, y] = view.at(x, y);
            let (col, row) = (x as usize / wide, y as usize / high);
            (x >= 0.0 && y >= 0.0 && col < canvas.cols && row < canvas.rows).then_some((col, row))
        };
        for ball in &self.dance.seen {
            if let Some((col, row)) = place(ball.x, ball.shadow) {
                let ink = if plain {
                    text::DIM
                } else {
                    self.faded([4, 4, 8])
                };
                grid.light(col, row, '░', ink);
            }
        }
        if canvas.kind == Kind::First {
            self.dots(canvas, grid);
            return;
        }
        for ball in &self.dance.seen {
            if let Some((col, row)) = ball.y.and_then(|y| place(ball.x, y)) {
                let glyph = ['.', '.', '·', '*', 'o', 'o', 'O', 'O'][ball.near / 2];
                grid.light(col, row, glyph, self.ink(grid, ball.near));
            }
        }
    }
}
