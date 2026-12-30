//! Thanks and greetings roll up. From ENDSCRL/MAIN.C by Wildfire, with the
//! text of the released demo.

use super::{FRAMES, Kind, Look, Part};
use crate::canvas::{BLACK, Canvas, Rgb, WHITE};
use crate::font::Font;
use crate::glyphs::Set;
use crate::text::{self, Grid};

const LOOKS: [Look; 2] = [
    (
        Kind::First,
        "End scroller: plain type that rolls up, the terminal's oldest trick.",
    ),
    (
        Kind::Second,
        "End scroller: the same, with the greeters' names built of letters.",
    ),
];

const TEXT: &str = include_str!("../../data/endscroll.txt");
/// Lines of the 400-line screen for a line of text, and pictures for each of
/// them. The source takes two, but then the text outlasts its music by three
/// minutes; with one it ends with the music.
const LINE: usize = 30;
const PACE: f64 = 1.0;

const INK: Rgb = [176, 184, 208];

enum Item {
    Type(&'static str),
    /// A heading: the text and what is built of letters for it.
    Head(&'static str, String),
    Gap,
}

/// The greeters' names in letters, for one size of window.
struct Built {
    key: (usize, usize),
    /// The heading each belongs to.
    grids: Vec<(usize, Grid)>,
}

pub struct Scroller {
    items: Vec<Item>,
    /// Lines of the screen for the whole text.
    length: usize,
    /// How much of the text has come in, 0 to 1.
    part: f64,
    font: Font,
    corners: Set,
    built: Option<Built>,
}

impl Scroller {
    pub fn new() -> Self {
        let mut length = 0;
        let mut items = Vec::new();
        for line in TEXT.lines() {
            // "[12" is a gap of twelve lines of the screen.
            let gap = line.strip_prefix('[').and_then(|n| n.parse::<usize>().ok());
            length += gap.unwrap_or(LINE);
            let name = line.strip_suffix(':').unwrap_or(line);
            let greeter = line.ends_with(':') && line.len() < 15 && !line.contains("USA");
            items.push(match gap {
                Some(_) => Item::Gap,
                None if line == "Second Reality" => Item::Head(line, line.into()),
                None if greeter && NAMES.contains(&name) => {
                    // The letters have no colon.
                    let (first, rest) = name.split_at(1);
                    let rest = if name == "GORE" { "ore" } else { rest };
                    Item::Head(line, format!("{first}{rest}"))
                }
                None => Item::Type(line),
            });
        }
        Self {
            items,
            length,
            part: 0.0,
            font: Font::new([[80; 3], [160; 3], [240; 3]]),
            corners: Set::new("dbqpPYL7JTV^/\\|-_\"',."),
            built: None,
        }
    }

    pub fn length(&self) -> f64 {
        self.length as f64 * PACE / FRAMES
    }

    fn build(&mut self, like: &Grid) {
        let key = (like.cols, like.rows);
        if self.built.as_ref().is_some_and(|built| built.key == key) {
            return;
        }
        let most = (like.rows / 5).clamp(6, 10);
        let mut grids = Vec::new();
        for (i, item) in self.items.iter().enumerate() {
            let Item::Head(_, name) = item else { continue };
            let mut grid = Grid::new(like.cols, most + most / 2, like.colours, like.wedges);
            text::blank(&mut grid, BLACK);
            let across = self.font.scale(&grid, name, most);
            if self.font.rows(across, most) < 6 {
                continue;
            }
            self.font
                .build(&mut grid, name, 0, (across, most), 1.0, &self.corners);
            grids.push((i, grid));
        }
        self.built = Some(Built { key, grids });
    }
}

const NAMES: [&str; 9] = [
    "Psi",
    "Wildfire",
    "Purple Motion",
    "Skaven",
    "Trug",
    "Pixel",
    "Abyss",
    "Marvel",
    "GORE",
];

impl Part for Scroller {
    fn draw(&mut self, time: f64, canvas: &mut Canvas) {
        canvas.clear(BLACK);
        self.part = time / self.length();
    }

    fn looks(&self) -> &'static [Look] {
        &LOOKS
    }

    fn text(&mut self, canvas: &Canvas, grid: &mut Grid) {
        text::blank(grid, BLACK);
        let large = canvas.kind == Kind::Second;
        if large {
            self.build(grid);
        }
        let heads: &[(usize, Grid)] = match &self.built {
            Some(built) if large => &built.grids,
            _ => &[],
        };
        let head = |i: usize| heads.iter().find(|(at, _)| *at == i).map(|(_, grid)| grid);
        // Two rows for a line, one for a gap: whole rows, as a terminal has.
        let rows = |i: usize| match self.items[i] {
            Item::Gap => 1,
            _ => head(i).map_or(2, |grid| grid.rows + 1),
        };
        let all: usize = (0..self.items.len()).map(rows).sum();
        let come = (self.part * all as f64) as i64;
        let mut row = grid.rows as i64 - come;
        for i in 0..self.items.len() {
            let high = rows(i) as i64;
            if row + high > 0 && row < grid.rows as i64 {
                match (&self.items[i], head(i)) {
                    (Item::Head(..), Some(built)) => {
                        for line in 0..built.rows {
                            let to = row + line as i64;
                            if (0..grid.rows as i64).contains(&to) {
                                let to = to as usize * grid.cols;
                                grid.cells[to..to + grid.cols]
                                    .copy_from_slice(&built.cells[line * grid.cols..][..grid.cols]);
                            }
                        }
                    }
                    (Item::Head(line, _), None) => write(grid, line, row, WHITE),
                    (Item::Type(line), _) => {
                        write(
                            grid,
                            line,
                            row,
                            if line.ends_with(':') { WHITE } else { INK },
                        );
                    }
                    (Item::Gap, _) => {}
                }
            }
            row += high;
        }
    }
}

fn write(grid: &mut Grid, line: &str, row: i64, ink: Rgb) {
    if row < 0 || row >= grid.rows as i64 {
        return;
    }
    let from = grid.cols.saturating_sub(line.chars().count()) / 2;
    for (col, glyph) in (from..grid.cols).zip(line.chars()) {
        if glyph != ' ' {
            grid.light(col, row as usize, glyph, ink);
        }
    }
}
