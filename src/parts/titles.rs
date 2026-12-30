//! Cards on black, then the credits over a slow view of a moonlit horizon.
//! From ALKU/MAIN.C; picture by Marvel, music by Skaven, code by Wildfire.

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Image, Picture, Rgb, WHITE, blend};
use crate::font::{Font, Line};
use crate::glyphs::Set;
use crate::mosaic;
use crate::s3m::Score;
use crate::scene::{BOTTOM, TOP};
use crate::text::{self, Edges, Grid, Style, Window};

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

const LOOKS: [Look; 3] = [
    (
        Kind::First,
        "Titles: big letters built of themselves, for letters are what we have.",
    ),
    (
        Kind::Second,
        "Titles: plain type, the way a terminal writes by itself.",
    ),
    (
        Kind::Blocks,
        "Titles: blocks, the picture of the first version.",
    ),
];

/// Lines of text on screen now, with their strength.
type Standing = Option<(&'static [Line], &'static [Built], f32)>;

/// The cards and credits for the look made of letters.
const BUILT: [&[Built]; 6] = [
    &[
        Built::Type("A"),
        Built::Letters("Future Crew"),
        Built::Type("Production"),
    ],
    &[
        Built::Type("First Presented at"),
        Built::Letters("Assembly 93"),
    ],
    &[
        Built::Type("Graphics"),
        Built::Letters("Marvel"),
        Built::Letters("Pixel"),
    ],
    &[
        Built::Type("Music"),
        Built::Letters("Purple Motion"),
        Built::Letters("Skaven"),
    ],
    &[
        Built::Type("Code"),
        Built::Letters("Psi"),
        Built::Letters("Trug"),
        Built::Letters("Wildfire"),
    ],
    &[
        Built::Type("Additional Design"),
        Built::Letters("Abyss"),
        Built::Letters("Gore"),
    ],
];

pub struct Titles {
    standing: Standing,
    night: Night,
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
            standing: None,
            night: Night::new(),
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
            let mut x0 = (t * FRAMES / SLOWNESS).min(320.0) as f32;
            if canvas.letters() {
                // Whole cells, as text scrolls: every character keeps its form.
                let step = canvas.cell().0 as f32 / view.sx;
                x0 = (x0 / step).round() * step;
            }
            self.horizon.draw(canvas, x0);
            canvas.fade(BLACK, 1.0 - (t / PICTURE_FADE) as f32);
        }
        self.standing = None;
        let cards = CARDS.iter().zip(self.cards).map(|c| (c, CARD));
        let credits = CREDITS.iter().zip(self.credits).map(|c| (c, CREDIT));
        for (((lines, start), hold), built) in cards.chain(credits).zip(BUILT) {
            let part = strength(time, start, hold);
            if part <= 0.0 {
                continue;
            }
            self.standing = Some((lines, built, part));
            if !canvas.letters() {
                self.font.draw(canvas, view, lines, part);
            }
        }
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        self.night.draw(grid, canvas);
        let Some((lines, built, part)) = self.standing else {
            return;
        };
        if canvas.kind == Kind::Second {
            type_lines(grid, lines, part);
        } else {
            self.night.build(&self.font, grid, built, part);
        }
    }
}

/// Writes the lines in the middle.
pub fn type_lines(grid: &mut Grid, lines: &[Line], part: f32) {
    let pitch = if grid.rows >= 40 { 4 } else { 3 };
    let high = (lines.len() - 1) * pitch + 1;
    for (i, (text, _)) in lines.iter().enumerate() {
        let row = grid.rows.saturating_sub(high) / 2 + i * pitch;
        type_line(grid, text, row, part);
    }
}

/// Writes a line in the middle of a row, its letters set apart.
fn type_line(grid: &mut Grid, text: &str, row: usize, part: f32) {
    let wide = text.chars().count() * 2 - 1;
    let (step, wide) = if wide <= grid.cols {
        (2, wide)
    } else {
        (1, wide / 2 + 1)
    };
    let from = grid.cols.saturating_sub(wide) / 2;
    if row < grid.rows {
        // No stars between the letters.
        for col in from.saturating_sub(1)..(from + wide + 1).min(grid.cols) {
            grid.cells[row * grid.cols + col].glyph = ' ';
        }
    }
    for (n, glyph) in text.chars().enumerate() {
        let col = from + n * step;
        if glyph != ' ' && col < grid.cols && row < grid.rows {
            let paper = grid.cells[row * grid.cols + col].paper;
            grid.light(col, row, glyph, blend(paper, WHITE, part));
        }
    }
}

/// Letters built of letters need this many rows to be read.
const LEAST_ROWS: usize = 6;

/// The night picture in characters, for the titles and the ships.
pub struct Night {
    tones: Set,
    corners: Set,
}

impl Night {
    pub fn new() -> Self {
        Self {
            tones: Set::ramp(" .:-=+*%#"),
            corners: Set::new("dbqpPYL7JTV^/\\|-_\"',."),
        }
    }

    pub fn style(&self) -> Style<'_> {
        Style {
            tones: &self.tones,
            edges: Edges::Tones,
            paper: [0.45, 1.0],
            print: 2.0,
            full: 0.5,
            dither: 0.8,
            edge: 1.0,
        }
    }

    /// One cell of the land: Mosaic, for it is soft light on slopes, and
    /// characters are louder than that. Without colours they have to do.
    pub fn land(&self, grid: &mut Grid, window: &Window, col: usize, row: usize) {
        if grid.plain() {
            text::picture_cell(grid, window, col, row, &self.style());
        } else {
            let cell = mosaic::cell(grid, window, col, row);
            grid.set(col, row, cell);
        }
    }

    pub fn draw(&self, grid: &mut Grid, canvas: &Canvas) {
        let window = Window::new(canvas);
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                self.land(grid, &window, col, row);
            }
        }
        text::stars(grid, canvas);
    }

    /// The lines in the middle: names in letters as large as fit, what comes
    /// before or after them in plain type.
    pub fn build(&self, font: &Font, grid: &mut Grid, lines: &[Built], part: f32) {
        let small = lines
            .iter()
            .filter(|line| matches!(line, Built::Type(_)))
            .count();
        let large = (lines.len() - small).max(1);
        let gap = usize::from(grid.rows >= 28);
        let free = (grid.rows * 9 / 10).saturating_sub(small * 2 + large * gap);
        let most = (free / large).clamp(1, (grid.rows / 4).max(6));
        let across = lines
            .iter()
            .filter_map(|line| match line {
                Built::Letters(text) => Some(font.scale(grid, text, most)),
                Built::Type(_) => None,
            })
            .fold(f32::MAX, f32::min);
        if font.rows(across, most) < LEAST_ROWS {
            for (i, line) in lines.iter().enumerate() {
                let (Built::Type(text) | Built::Letters(text)) = line;
                let row = (grid.rows + 1).saturating_sub(lines.len() * 3) / 2 + i * 3;
                type_line(grid, text, row, part);
            }
            return;
        }
        // First only measure, then write.
        let mut high = 0;
        for write in [false, true] {
            let mut row = if write {
                grid.rows.saturating_sub(high) / 2
            } else {
                0
            };
            let first = row;
            for line in lines {
                match line {
                    Built::Type(text) => {
                        if write {
                            type_line(grid, text, row, part);
                        }
                        row += 2;
                    }
                    Built::Letters(text) => {
                        let strength = if write { part } else { 0.0 };
                        let top = if write { row } else { grid.rows };
                        row += font.build(grid, text, top, (across, most), strength, &self.corners)
                            + gap;
                    }
                }
            }
            high = row - first;
        }
    }
}

/// A line in the look made of letters.
pub enum Built {
    Type(&'static str),
    Letters(&'static str),
}

/// The view of the horizon, with its stars kept apart: a star is one pixel of
/// the original and would vanish between the blocks.
pub struct Horizon {
    land: Image,
    /// The land with its light and shadow brought out, for the terminal.
    clear: Image,
    stars: Vec<(f32, f32, Rgb)>,
}

/// The sky ends above this line of the picture, and a star is this much
/// brighter than the sky.
const SKY: usize = 100;
const STAR: i32 = 24;
/// A film's colours differ this much from the land's without meaning it.
const OTHER: u8 = 20;
const SPARK: u8 = 60;

/// Land is brighter than this, and begins below this line.
const GROUND: f32 = 0.045;
const HIGHEST: usize = 20;

/// The picture is dark and its shades lie close together. The land loses its
/// grain, every place in it is moved away from the light around it, and all of
/// it is lifted. The sky stays as it is.
fn bring_out(land: &Image) -> Image {
    const AROUND: usize = 14;
    const APART: f32 = 1.2;
    const LIFT: f32 = 1.55;
    let (wide, high) = (land.w, land.px.len() / land.w);
    let light: Vec<f32> = land.px.iter().map(|px| text::brightness(*px)).collect();
    let ridge: Vec<usize> = (0..wide)
        .map(|x| {
            // A few lines of land in a row, so that no star counts.
            (HIGHEST..high - 6)
                .find(|y| (0..6).all(|down| light[(y + down) * wide + x] > GROUND))
                .unwrap_or(high)
        })
        .collect();
    let mean = |x: usize, y: usize, across: usize, down: usize| {
        let (mut sum, mut count) = ([0.0f32; 3], 0.0f32);
        let from = x.saturating_sub(across);
        for (x, top) in (from..(x + across + 1).min(wide)).zip(&ridge[from..]) {
            for y in y.saturating_sub(down).max(*top)..(y + down + 1).min(high) {
                for (sum, value) in sum.iter_mut().zip(land.px[y * wide + x]) {
                    *sum += f32::from(value);
                }
                count += 1.0;
            }
        }
        sum.map(|sum| sum / count.max(1.0))
    };
    let mut out = land.clone();
    for (x, top) in ridge.iter().enumerate() {
        for y in *top..high {
            let (here, around) = (mean(x, y, 2, 1), mean(x, y, AROUND, AROUND / 3));
            out.px[y * wide + x] = std::array::from_fn(|i| {
                let value = here[i] + (here[i] - around[i]) * APART;
                (value * LIFT).clamp(here[i] * 0.4, 255.0) as u8
            });
        }
    }
    out
}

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
        let clear = bring_out(&land);
        Self { land, clear, stars }
    }

    /// Shows 320 columns from column `x0`.
    pub fn draw(&self, canvas: &mut Canvas, x0: f32) {
        let view = canvas.view(TOP, BOTTOM);
        let land = if canvas.kind == Kind::Blocks {
            &self.land
        } else {
            &self.clear
        };
        canvas.paint(view, |[u, v]| {
            let inside = (0.0..320.0).contains(&u) && (TOP..BOTTOM).contains(&v);
            inside.then(|| land.sample(x0 + u, v - TOP))
        });
        self.draw_stars(canvas, x0, 255);
    }

    /// A film over the land from column 320 on, with the land brought out as in
    /// `draw`, and where the film shows something else than land.
    /// `first` is the film's first picture: its colours for the land differ a
    /// little from ours, and only the spark in it is no land.
    pub fn under(&self, film: &Image, first: &Image) -> (Image, Vec<bool>) {
        let mut out = film.clone();
        let mut other = vec![false; film.px.len()];
        for (y, line) in out.px.chunks_exact_mut(film.w).enumerate() {
            let Some(row) = y.checked_sub(TOP as usize).filter(|row| *row < self.land.h) else {
                continue;
            };
            for (x, px) in line.iter_mut().enumerate() {
                let at = row * self.land.w + 320 + x;
                let clear = self.clear.px[at];
                let mut land = first.px[y * film.w + x];
                if (0..3).any(|i| land[i].abs_diff(self.land.px[at][i]) > SPARK) {
                    land = self.land.px[at];
                }
                let most = (0..3).map(|i| px[i].abs_diff(land[i])).max();
                other[y * film.w + x] = most > Some(OTHER);
                *px = std::array::from_fn(|i| {
                    let value = i32::from(clear[i]) + i32::from(px[i]) - i32::from(land[i]);
                    value.clamp(0, 255) as u8
                });
            }
        }
        (out, other)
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
            if canvas.letters() {
                let under = canvas.px[y as usize * canvas.w + x as usize];
                if under.iter().all(|value| *value <= limit) {
                    canvas.stars.push((x, y, *colour));
                }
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
