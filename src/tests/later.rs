//! The parts from the vector balls to the hidden one. Times are seconds in a
//! part, so that parts before it can come and go.

use super::{KINDS, ordinary, wedge};
use crate::canvas::{BLACK, Canvas};
use crate::cells::{Colours, Painter};
use crate::parts::Kind;
use crate::show::Show;
use crate::text::Grid;

const MOMENTS: [(&str, &[f64]); 7] = [
    ("Vector balls", &[1.0, 7.0, 22.0, 31.0, 36.0]),
    ("Mirror balls", &[3.5, 8.0, 16.0, 22.0, 28.5]),
    ("Sine field", &[2.0, 14.0, 20.0, 27.0]),
    ("End logo", &[0.2, 1.2, 5.0, 9.6]),
    ("Credits", &[0.3, 3.0, 4.6, 18.0, 53.0, 108.0]),
    ("End scroller", &[3.0, 40.0, 90.0, 165.0]),
    ("Hidden part", &[2.0, 15.0, 22.0, 45.0, 60.0]),
];

fn moments(show: &Show) -> Vec<(&'static str, f64)> {
    let mut out = Vec::new();
    for (name, times) in MOMENTS {
        let entry = show.entries.iter().find(|entry| entry.name == name);
        let start = entry.expect("the part is in the show").start;
        out.extend(times.iter().map(|time| (name, start + time)));
    }
    out
}

fn glyphs(grid: &Grid) -> String {
    grid.cells.iter().map(|cell| cell.glyph).collect()
}

#[test]
fn every_moment_shows_something_in_ordinary_characters() {
    let mut show = Show::new();
    for kind in KINDS {
        show.set_looks(kind);
        for (n, (name, time)) in moments(&show).into_iter().enumerate() {
            for (cols, rows) in [(80, 24), (160, 50), (24, 9)] {
                let colours = [Colours::True, Colours::Palette, Colours::None][n % 3];
                let mut canvas = Canvas::new(cols, rows);
                let mut grid = Grid::new(cols, rows, colours, true);
                show.picture(time, &mut canvas, &mut grid);
                let seen = |c: &&crate::text::Cell| c.glyph != ' ' || c.paper != BLACK;
                let filled = grid.cells.iter().filter(seen).count();
                assert!(
                    filled > 3,
                    "{name} is empty at {time}, {cols}x{rows} {kind:?}"
                );
                for cell in &grid.cells {
                    let good = ordinary(cell.glyph) || wedge(cell.glyph);
                    assert!(good, "{:?} in {name} at {time}", cell.glyph);
                }
            }
        }
    }
}

#[test]
fn a_pause_sends_nothing() {
    let mut show = Show::new();
    for kind in KINDS {
        show.set_looks(kind);
        for (n, (name, time)) in moments(&show).into_iter().enumerate() {
            let colours = [Colours::True, Colours::Palette, Colours::None][n % 3];
            let mut canvas = Canvas::new(100, 30);
            let mut grid = Grid::new(100, 30, colours, true);
            let mut painter = Painter::new();
            for _ in 0..3 {
                show.picture(time, &mut canvas, &mut grid);
                painter.encode(&grid, &[]);
            }
            show.picture(time, &mut canvas, &mut grid);
            let more = painter.encode(&grid, &[]).len();
            assert!(more == 0, "{more} bytes in {name} at {time}, {kind:?}");
        }
    }
}

#[test]
fn jumping_and_going_back_give_the_picture_of_playing_through() {
    let mut straight = Show::new();
    let mut jumping = Show::new();
    for kind in [Kind::First, Kind::Second] {
        straight.set_looks(kind);
        jumping.set_looks(kind);
        for (name, time) in moments(&straight) {
            let mut canvas = Canvas::new(60, 20);
            let mut other = Canvas::new(60, 20);
            for step in (0..=70).rev() {
                straight.draw(time - f64::from(step) / 35.0, &mut canvas);
            }
            jumping.draw(time + 3.0, &mut other);
            jumping.draw(time, &mut other);
            assert!(canvas.px == other.px, "{name} at {time}: pixels");
            assert!(canvas.lines == other.lines, "{name} at {time}: lines");
            // The text of both on an empty window.
            let [mut one, mut two] = [(); 2].map(|()| Grid::new(60, 20, Colours::True, true));
            let part = straight.current(time);
            straight.put(part, &canvas, &mut one);
            jumping.put(part, &other, &mut two);
            assert!(glyphs(&one) == glyphs(&two), "{name} at {time}: text");
        }
    }
}

#[test]
fn names_and_texts_can_be_read() {
    let mut show = Show::new();
    let start = |show: &Show, name| {
        let entry = show.entries.iter().find(|entry| entry.name == name);
        entry.unwrap().start
    };
    for (part, time, words) in [
        ("Credits", 3.0, "GRAPHICS - MARVEL"),
        ("End scroller", 4.0, "This demo won the Assembly'93"),
        (
            "Hidden part",
            26.0,
            "to say here, let's tell you the reasons why....",
        ),
        ("Hidden part", 55.0, "3) And of course being lazy...."),
    ] {
        for (cols, rows) in [(80, 24), (100, 30), (160, 50)] {
            let mut canvas = Canvas::new(cols, rows);
            let mut grid = Grid::new(cols, rows, Colours::True, true);
            let time = start(&show, part) + time;
            show.picture(time, &mut canvas, &mut grid);
            assert!(glyphs(&grid).contains(words), "{words} at {cols}x{rows}");
        }
    }
}

#[test]
#[ignore = "prints how many characters change from picture to picture"]
fn calm_of_the_later_parts() {
    let mut show = Show::new();
    for kind in KINDS {
        show.set_looks(kind);
        for (name, time) in moments(&show) {
            let mut canvas = Canvas::new(100, 30);
            let mut grid = Grid::new(100, 30, Colours::True, true);
            show.picture(time - 0.2, &mut canvas, &mut grid);
            let (mut changed, begin) = (0, std::time::Instant::now());
            for i in 1..=35 {
                let before = glyphs(&grid);
                show.picture(time - 0.2 + f64::from(i) / 35.0, &mut canvas, &mut grid);
                let now = glyphs(&grid);
                changed += before
                    .chars()
                    .zip(now.chars())
                    .filter(|(a, b)| a != b)
                    .count();
            }
            let ms = begin.elapsed().as_secs_f64() / 0.035;
            println!(
                "{kind:?} {name} {time:.1}: {:.1}% {ms:.2} ms",
                changed as f64 / 1050.0
            );
        }
    }
}
