//! A text runs over a moonlit hill, behind leaves. From FOREST/READ2.PAS and
//! ROUTINES.ASM by Trug.

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Picture, Rgb, WHITE, blend, vga};
use crate::glyphs::{Set, dither};
use crate::s3m::Score;
use crate::text::{self, Cell, Grid, Window, brightness};

const LOOKS: [Look; 4] = [
    (
        Kind::First,
        "Forest scroller: letters built of themselves climb the hill behind leaves.",
    ),
    (
        Kind::Second,
        "Forest scroller: the line as plain type, a cell for each letter.",
    ),
    (
        Kind::Mosaic,
        "Forest scroller: Mosaic, close to the original's bent letters.",
    ),
    (Kind::Blocks, "Forest scroller: blocks, the plain picture."),
];

/// Pictures in which the leaves come in, and in which all
/// goes out.
const LEAVES: i32 = 64;

const OUT: i32 = 64;
/// Pictures for each step of the text.
const SLOWNESS: i32 = 3;
/// The text's columns on the hill, and where its first one stands at first.
const COLUMNS: i32 = 237;
const FIRST: i32 = 104;
/// The picture's colours below this are hill and sky; the text's lie 128
/// above them.
const SKY: u8 = 32;
const ABOVE: u8 = 128;

const TEXT: &str = "ANOTHER WAY TO SCROLL";
/// The column of the text's picture where each letter begins.
const STARTS: [usize; 21] = [
    0, 34, 67, 99, 132, 165, 199, 232, 240, 285, 318, 353, 360, 397, 431, 440, 478, 510, 544, 576,
    608,
];

/// Times the line of plain type may come.
const REPEATS: usize = 40;

/// What a pixel of the canvas is.
const HILLSIDE: u16 = 1;
const LEAF: u16 = 2;
/// Letters, from here on by their place in the text.
pub const LETTER: u16 = 3;

pub struct Forest {
    ground: Picture,
    /// Column and line of the text for every pixel, 255 where none can be.
    map: &'static [u8],
    scroll: Picture,
    out: i32,
    leaves: Set,
    slope: Set,
    edges: Set,
    /// The ridge that plain type walks on: a place on screen for every column.
    ridge: Vec<[f32; 2]>,
    shift: i32,
    light: f32,
}

impl Forest {
    /// Seconds from the start until all has gone out.
    pub fn length(score: &Score, start: f64) -> f64 {
        Self::out(score, start) + f64::from(OUT + 1) / FRAMES
    }

    fn out(score: &Score, start: f64) -> f64 {
        score.time_of(45, 64 - 11) - start
    }

    pub fn new(score: &Score, start: f64) -> Self {
        let map = include_bytes!("../../data/forest.map");
        Self {
            ground: Picture::load(include_bytes!("../../data/forest.pic")),
            map,
            scroll: Picture::load(include_bytes!("../../data/scroll.pic")),
            out: (Self::out(score, start) * FRAMES) as i32,
            leaves: Set::ramp(" '\"*%&"),
            slope: Set::ramp(" .-~:=+"),
            edges: Set::new("dbqpPYL7JTV^/\\|-_\"',."),
            ridge: ridge(map),
            shift: 0,
            light: 0.0,
        }
    }

    /// The colour's number and the kind of a pixel of the original's screen.
    fn pixel(&self, x: usize, y: usize) -> (u8, u16) {
        let at = y * 320 + x;
        let ground = self.ground.px[at];
        let kind = if ground < SKY { HILLSIDE } else { LEAF };
        let (column, line) = (self.map[at * 2], self.map[at * 2 + 1]);
        if column == 255 {
            return (ground, kind);
        }
        let column = i32::from(column) - self.shift;
        if !(0..self.scroll.w as i32).contains(&column) {
            return (ground, kind);
        }
        let text = self.scroll.px[usize::from(line) * self.scroll.w + column as usize];
        if text == 0 {
            return (ground, kind);
        }
        let letter = STARTS.partition_point(|start| *start <= column as usize) - 1;
        // Leaves that the text's places reach stay leaves.
        let kind = if ground < SKY {
            LETTER + letter as u16
        } else {
            LEAF
        };
        (ground.wrapping_add(text).wrapping_add(ABOVE), kind)
    }

    /// Plain type along the ridge, as far as no leaf is in front.
    fn walk(&self, canvas: &Canvas, grid: &mut Grid) {
        let view = canvas.view(0.0, 200.0);
        let window = Window::new(canvas);
        let (wide, high) = canvas.cell();
        // The text's own columns are far apart; type stands two cells apart.
        let pitch = 2.0 * wide as f32 / view.sx;
        let long: Vec<f32> = self
            .ridge
            .windows(2)
            .scan(0.0, |sum, pair| {
                *sum += (pair[1][0] - pair[0][0]).hypot((pair[1][1] - pair[0][1]) * 1.2);
                Some(*sum)
            })
            .collect();
        // The first letter has the original's place and pace. The line is much
        // shorter this way, so it comes again and again.
        let whole = long[long.len() - 1];
        let first = self.shift as f32 * whole / long.len() as f32;
        let line = TEXT.chars().chain([' '; 7]).cycle();
        for (n, glyph) in line.take(REPEATS * (TEXT.len() + 7)).enumerate() {
            let walked = first + n as f32 * pitch;
            if walked > whole {
                break;
            }
            if walked < 0.0 || glyph == ' ' {
                continue;
            }
            let at = long.partition_point(|sum| *sum < walked);
            let Some([x, y]) = self.ridge.get(at) else {
                continue;
            };
            let [x, y] = view.at(*x, *y);
            let (col, row) = ((x / wide as f32) as usize, (y / high as f32) as usize);
            if x >= 0.0 && col < grid.cols && row < grid.rows && window.mark(col, row).1 != LEAF {
                let cell = &mut grid.cells[row * grid.cols + col];
                cell.paper = blend(cell.paper, BLACK, 0.45);
                let paper = cell.paper;
                grid.light(col, row, glyph, blend(paper, WHITE, self.light));
            }
        }
    }
}

/// The text's line at a third of its height, in places of the screen. Leaves
/// hide parts of it: gaps are bridged.
fn ridge(map: &[u8]) -> Vec<[f32; 2]> {
    let mut sums = vec![[0.0f32; 3]; COLUMNS as usize];
    for (at, place) in map.as_chunks::<2>().0.iter().enumerate() {
        if place[0] != 255 && (3..=6).contains(&place[1]) {
            let sum = &mut sums[usize::from(place[0])];
            sum[0] += (at % 320) as f32;
            sum[1] += (at / 320) as f32;
            sum[2] += 1.0;
        }
    }
    let known: Vec<(usize, [f32; 2])> = sums
        .iter()
        .enumerate()
        .filter(|(_, sum)| sum[2] > 0.0)
        .map(|(n, sum)| (n, [sum[0] / sum[2], sum[1] / sum[2]]))
        .collect();
    let mut out: Vec<[f32; 2]> = Vec::new();
    for pair in known.windows(2) {
        let [(from, a), (to, b)] = [pair[0], pair[1]];
        for n in from..to {
            let part = (n - from) as f32 / (to - from) as f32;
            out.push(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part));
        }
    }
    // Smoothed, and only as far as it climbs: behind the top are leaves.
    let mean = |n: usize| {
        let near = &out[n.saturating_sub(6)..(n + 7).min(out.len())];
        let sum = near
            .iter()
            .fold([0.0; 2], |sum, at| [sum[0] + at[0], sum[1] + at[1]]);
        sum.map(|v| v / near.len() as f32)
    };
    let smooth: Vec<[f32; 2]> = (0..out.len()).map(mean).collect();
    let top = smooth
        .windows(2)
        .position(|pair| pair[1][1] > pair[0][1] || pair[1][0] < pair[0][0]);
    smooth[..=top.unwrap_or(out.len() - 1)].to_vec()
}

impl Part for Forest {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let frame = (time * FRAMES) as i32;
        let since = frame - LEAVES;
        // Colours come in and go out by one level at a time, each until it is
        // there, as the original counts them.
        let gone = (frame - self.out).max(0);
        let leaves = frame.min(63);
        let hill = (since / 2).clamp(0, 63);
        self.shift = FIRST - since.max(0) / SLOWNESS;
        self.light = (hill - gone).max(0) as f32 / 63.0;
        if gone > OUT {
            return;
        }
        let colours: Vec<[Rgb; 2]> = self
            .ground
            .palette
            .iter()
            .map(|rgb| {
                [hill, leaves].map(|most| rgb.map(|v| vga((i32::from(v).min(most) - gone).max(0))))
            })
            .collect();
        let view = canvas.view(0.0, 200.0);
        let plain = canvas.kind == Kind::Second;
        let shift = self.shift;
        if plain {
            // No letters on the hill itself.
            self.shift = i32::MAX / 2;
        }
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let [u, v] = view.back(x, y);
                if !(0.0..320.0).contains(&u) || !(0.0..200.0).contains(&v) {
                    continue;
                }
                let (colour, mark) = self.pixel(u as usize, v as usize);
                let slow = colour < SKY || (ABOVE..ABOVE + SKY).contains(&colour);
                canvas.px[y * canvas.w + x] = colours[usize::from(colour)][usize::from(!slow)];
                canvas.marks[y * canvas.w + x] = mark;
            }
        }
        self.shift = shift;
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        let window = Window::new(canvas);
        let (wide, high) = canvas.cell();
        let full = (wide * high) as f32;
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let mut counts = [0.0f32; 3];
                let mut letter = 0;
                window.pixels(col, row, |_, at| match canvas.marks[at] {
                    0 => {}
                    HILLSIDE => counts[0] += 1.0,
                    LEAF => counts[1] += 1.0,
                    mark => {
                        counts[2] += 1.0;
                        letter = mark - LETTER;
                    }
                });
                let old = grid.old(col, row).glyph;
                let mean = window.mean(col, row);
                let light = brightness(mean);
                let nudge = dither(col, row) * 0.35;
                let [_, leaf, text] = counts.map(|count| count / full);
                let share = text / (1.0 - leaf).max(0.3);
                let cell = if leaf >= 0.5 {
                    // Leaves are dark: their light counts double and more.
                    let glyph = self.leaves.tone(light * 4.0 + 0.1, nudge, old);
                    let gain = if grid.plain() { 1.6 } else { 2.3 };
                    let ink = mean.map(|v| (f32::from(v) * gain).min(255.0) as u8);
                    Cell {
                        glyph: if light < 0.012 { ' ' } else { glyph.char },
                        ink,
                        paper: blend(BLACK, mean, 0.6),
                    }
                } else if share > 0.22 && self.light > 0.0 {
                    let glyph = if share > 0.5 {
                        TEXT.as_bytes()[usize::from(letter)] as char
                    } else {
                        let (glyph, _) = window.fit(col, row, &self.edges, old, |at| {
                            f32::from(u8::from(canvas.marks[at] >= LETTER))
                        });
                        glyph.char
                    };
                    let ink = blend(mean, WHITE, 0.8 * self.light);
                    Cell {
                        glyph,
                        ink,
                        paper: blend(BLACK, mean, 0.6),
                    }
                } else {
                    let glyph = self.slope.tone(light * 1.7, nudge, old);
                    let ink = mean.map(|v| (f32::from(v) * 1.5).min(255.0) as u8);
                    Cell {
                        glyph: glyph.char,
                        ink,
                        paper: blend(BLACK, mean, 0.8),
                    }
                };
                let cell = if grid.plain() {
                    let ink = if leaf >= 0.5 {
                        text::DIM
                    } else if share > 0.22 {
                        text::BOLD
                    } else {
                        text::strength(cell.ink)
                    };
                    Cell {
                        glyph: if light < 0.012 { ' ' } else { cell.glyph },
                        ink,
                        paper: BLACK,
                    }
                } else {
                    cell
                };
                grid.set(col, row, cell);
            }
        }
        if canvas.kind == Kind::Second {
            self.walk(canvas, grid);
        }
    }
}
