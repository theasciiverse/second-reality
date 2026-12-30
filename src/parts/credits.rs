//! 21 small pictures of the parts, each with the people who made it. From
//! CREDITS/MAIN.C by Wildfire. The pictures and names are those of the
//! released program; the source beside it is older.

use super::blast::TONES;
use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Image, Rgb, blend, vga};
use crate::cells::Colours;
use crate::glyphs::Set;
use crate::mosaic;
use crate::text::{self, Cell, Edges, Grid, Style};

const LOOKS: [Look; 2] = [
    (
        Kind::First,
        "Credits: portraits in characters and typed names, a bow to BB.",
    ),
    (
        Kind::Second,
        "Credits: Mosaic pictures over the names, placed as in 1993.",
    ),
];

const WIDE: usize = 160;
const HIGH: usize = 100;
/// How far a card has to go, and pictures for which it stands.
const WAY: i32 = 200 * 128;
const STAND: usize = 200;
/// Cells across for each row of a picture, on a 4:3 screen.
const SHAPE: f32 = 8.0 / 3.0;
/// Room for the longest line, and between it and the picture.
const LINE: usize = 21;
const GAP: usize = 3;

const ROLE: Rgb = [128, 136, 160];
const NAME: Rgb = [240, 244, 255];

struct Card {
    picture: Image,
    lines: Vec<&'static str>,
}

/// Where a card is: which one, how far from its place on the way in and on
/// the way out (0 to 1), and the pictures since it began.
#[derive(Clone, Copy, Default)]
struct Now {
    card: usize,
    coming: f32,
    leaving: f32,
    since: usize,
}

/// The picture on show in cells, kept while it slides.
struct Shown {
    key: (usize, usize, usize, Colours, Kind),
    grid: Grid,
}

pub struct Credits {
    cards: Vec<Card>,
    /// The way of a card in and out, picture by picture.
    coming: Vec<f32>,
    leaving: Vec<f32>,
    now: Option<Now>,
    shown: Option<Shown>,
    tones: Set,
}

impl Credits {
    pub fn new() -> Self {
        let mut lines = include_str!("../../data/credits.txt").split("\n\n");
        let cards = include_bytes!("../../data/credits.dat")
            .chunks_exact(768 + WIDE * HIGH)
            .map(|data| {
                let (palette, px) = data.split_at(768);
                let palette = palette.as_chunks::<3>().0;
                Card {
                    picture: Image {
                        w: WIDE,
                        h: HIGH,
                        px: px
                            .iter()
                            .map(|i| palette[usize::from(*i)].map(|v| vga(i32::from(v))))
                            .collect(),
                    },
                    lines: lines.next().unwrap_or("").trim().split('\n').collect(),
                }
            })
            .collect();
        let part = |way: i32| way as f32 / WAY as f32;
        // In it slows down, out it falls.
        let coming = std::iter::successors(Some(WAY), |way| Some(way * 12 / 13))
            .take_while(|way| *way > 0)
            .map(part)
            .collect();
        let leaving = (0..)
            .map(|n| n * (n - 1) / 2 * 15)
            .take_while(|way| *way < WAY)
            .map(part)
            .collect();
        Self {
            cards,
            coming,
            leaving,
            now: None,
            shown: None,
            tones: Set::ramp(TONES),
        }
    }

    /// Pictures for which one card is on the screen.
    fn card(&self) -> usize {
        self.coming.len() + STAND + self.leaving.len()
    }

    pub fn length(&self) -> f64 {
        (self.card() * self.cards.len()) as f64 / FRAMES
    }

    /// Puts a card's picture into a grid of its own.
    fn portrait(&mut self, card: usize, size: (usize, usize), kind: Kind, like: &Grid) {
        let key = (card, size.0, size.1, like.colours, kind);
        if self.shown.as_ref().is_some_and(|shown| shown.key == key) {
            return;
        }
        let picture = &self.cards[card].picture;
        let mut canvas = Canvas::new(size.0, size.1);
        let (sx, sy) = (WIDE as f32 / canvas.w as f32, HIGH as f32 / canvas.h as f32);
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                canvas.px[y * canvas.w + x] =
                    picture.sample((x as f32 + 0.5) * sx, (y as f32 + 0.5) * sy);
            }
        }
        // A drawing on white paper is printed on it.
        let light: usize = picture.px.iter().map(|rgb| usize::from(rgb[1])).sum();
        let white = light / picture.px.len() > 190;
        let mut grid = Grid::new(size.0, size.1, like.colours, like.wedges);
        if kind == Kind::Second && !grid.plain() {
            mosaic::picture(&mut grid, &canvas);
        } else {
            let style = Style {
                tones: &self.tones,
                edges: Edges::Tones,
                paper: [0.5, 0.95],
                print: if white { 0.7 } else { 1.0 },
                full: 0.65,
                dither: 0.8,
                edge: 1.0,
            };
            text::picture(&mut grid, &canvas, &style);
        }
        self.shown = Some(Shown { key, grid });
    }
}

/// Writes a line, the name brighter than the job, `count` letters of it.
fn write(grid: &mut Grid, line: &str, (col, row): (i32, i32), count: usize) {
    let name = line.find(" - ").map_or(0, |at| at + 3);
    for (i, glyph) in line.chars().enumerate().take(count) {
        let col = col + i as i32;
        if glyph == ' ' || col < 0 || row < 0 {
            continue;
        }
        let (col, row) = (col as usize, row as usize);
        if col < grid.cols && row < grid.rows {
            grid.light(col, row, glyph, if i < name { ROLE } else { NAME });
        }
    }
}

impl Part for Credits {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        let frame = (time * FRAMES + 0.001) as usize;
        let (card, since) = (frame / self.card(), frame % self.card());
        self.now = (card < self.cards.len()).then(|| Now {
            card,
            since,
            coming: self.coming.get(since).copied().unwrap_or(0.0),
            leaving: since
                .checked_sub(self.coming.len() + STAND)
                .map_or(0.0, |at| self.leaving[at]),
        });
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        text::blank(grid, BLACK);
        let Some(now) = self.now else { return };
        let (cols, rows) = (grid.cols, grid.rows);
        let beside = cols.saturating_sub(LINE + GAP + 4);
        let typed = canvas.kind == Kind::First && beside >= 24;
        let (room, most) = if typed {
            (beside, rows * 4 / 5)
        } else {
            (cols * 9 / 10, rows * 11 / 20)
        };
        let high = most.min((room as f32 / SHAPE) as usize).max(1);
        let wide = ((high as f32 * SHAPE) as usize).max(1);
        self.portrait(now.card, (wide, high), canvas.kind, grid);
        let lines = &self.cards[now.card].lines;
        let block = lines.len() * 2 - 1;
        let (left, top, text_top) = if typed {
            let left = (cols - wide - GAP - LINE) / 2;
            (left, (rows - high) / 2, (rows.saturating_sub(block)) / 2)
        } else {
            let top = rows.saturating_sub(high + block + 1) / 3;
            let below = rows - top - high;
            let left = cols.saturating_sub(wide) / 2;
            (left, top, top + high + below.saturating_sub(block) / 2)
        };

        // The picture comes from the right and leaves to the left, by whole
        // cells, so that its characters stay what they are.
        let slide = now.coming * (cols - left) as f32 - now.leaving * (left + wide) as f32;
        let from = left as i32 + slide.round() as i32;
        if let Some(shown) = &self.shown {
            for row in 0..high.min(rows) {
                for col in 0..wide {
                    let place = from + col as i32;
                    if (0..cols as i32).contains(&place) {
                        let cell: Cell = shown.grid.cells[row * wide + col];
                        grid.set(place as usize, top + row, cell);
                    }
                }
            }
        }
        // The text sinks when the card leaves.
        let down = (now.leaving * (rows - text_top) as f32).round() as i32;
        let mut left_over = if typed {
            now.since.saturating_sub(24) / 2
        } else {
            usize::MAX
        };
        let rise = if typed {
            0
        } else {
            (now.coming * (rows - text_top) as f32).round() as i32
        };
        for (i, line) in lines.iter().enumerate() {
            let row = (text_top + i * 2) as i32 + down + rise;
            let col = if typed {
                left + wide + GAP
            } else {
                cols.saturating_sub(line.len()) / 2
            } as i32;
            write(grid, line, (col, row), left_over);
            if typed && left_over < line.len() {
                write(grid, "_", (col + left_over as i32, row), 1);
                break;
            }
            left_over = left_over.saturating_sub(line.len());
        }
        if !grid.plain() && now.leaving > 0.7 {
            // The last steps are long: soften them.
            let part = (now.leaving - 0.7) / 0.3;
            for cell in &mut grid.cells {
                cell.ink = blend(cell.ink, BLACK, part);
                cell.paper = blend(cell.paper, BLACK, part);
            }
        }
    }
}
