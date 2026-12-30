use crate::canvas::{BLACK, Canvas, WHITE};
use crate::cells::{Colours, Label, Painter};
use crate::glyphs::{FIELDS, HIGH, WIDE};
use crate::mosaic;
use crate::parts::Kind;
use crate::s3m::{Player, RATE, Score};
use crate::show::{Show, Tape, modules};
use crate::text::{EMPTY, Grid};

mod early;
mod later;

const SIZES: [(usize, usize); 7] = [
    (80, 24),
    (100, 30),
    (20, 8),
    (200, 60),
    (30, 60),
    (200, 10),
    (1, 1),
];

const KINDS: [Kind; 4] = [Kind::First, Kind::Second, Kind::Mosaic, Kind::Blocks];

/// One moment inside every part, some parts more than once.
const MOMENTS: [(&str, f64); 33] = [
    ("Titles", 17.0),
    ("Titles", 55.0),
    ("Ships", 4.1),
    ("Explosion", 1.6),
    ("Explosion", 8.0),
    ("Glass bodies", 8.1),
    ("Glass bodies", 24.6),
    ("Dot tunnel", 9.5),
    ("Circles", 1.5),
    ("Circles", 6.0),
    ("Circles", 14.0),
    ("Bars and troll", 0.1),
    ("Bars and troll", 6.0),
    ("Bars and troll", 16.0),
    ("Bars and troll", 26.0),
    ("Bars and troll", 31.0),
    ("Bars and troll", 34.0),
    ("Bars and troll", 38.0),
    ("Forest scroller", 0.6),
    ("Forest scroller", 8.0),
    ("Forest scroller", 28.5),
    ("Lens", 0.5),
    ("Lens", 9.0),
    ("Rotozoomer", 3.0),
    ("Rotozoomer", 12.0),
    ("Rotozoomer", 28.0),
    ("Plasma", 7.3),
    ("Plasma", 22.3),
    ("Plasma cube", 19.6),
    ("Jumping picture", 0.8),
    ("Jumping picture", 2.2),
    ("City", 16.1),
    ("End", 4.4),
];

/// Seconds in the show of `after` seconds into a part.
fn moment(show: &Show, (name, after): (&str, f64)) -> f64 {
    let entry = show.entries.iter().find(|entry| entry.name == name);
    entry.expect(name).start + after
}

fn moments(show: &Show) -> [f64; MOMENTS.len()] {
    MOMENTS.map(|at| moment(show, at))
}

/// Characters every terminal font has, apart from the wedges and sextants.
fn ordinary(glyph: char) -> bool {
    matches!(glyph, ' '..='~' | '·' | 'ä' | 'ö' | '\u{2500}'..='\u{259f}' | '\u{2800}'..='\u{28ff}')
}

fn wedge(glyph: char) -> bool {
    matches!(glyph, '\u{1fb00}'..='\u{1fb6f}')
}

#[test]
fn every_look_draws_at_every_size_in_ordinary_characters() {
    let mut show = Show::new();
    for kind in KINDS {
        show.set_looks(kind);
        for (n, (cols, rows)) in SIZES.into_iter().enumerate() {
            let colours = [Colours::True, Colours::Palette, Colours::None][n % 3];
            for wedges in [false, true] {
                let mut canvas = Canvas::new(cols, rows);
                let mut grid = Grid::new(cols, rows, colours, wedges);
                let mut painter = Painter::new();
                // Another offset for every size, so the sizes see other moments.
                let mut time = n as f64 * 0.37;
                while time < show.length + 1.0 {
                    show.picture(time, &mut canvas, &mut grid);
                    painter.encode(&grid, &[]);
                    for cell in &grid.cells {
                        let good = ordinary(cell.glyph) || wedges && wedge(cell.glyph);
                        assert!(good, "{:?} at {time} in {kind:?}", cell.glyph);
                    }
                    time += 5.3;
                }
            }
        }
    }
}

#[test]
fn a_picture_that_stands_still_sends_nothing() {
    let mut show = Show::new();
    for kind in KINDS {
        show.set_looks(kind);
        for colours in [Colours::True, Colours::Palette, Colours::None] {
            for time in moments(&show) {
                let mut canvas = Canvas::new(100, 30);
                let mut grid = Grid::new(100, 30, colours, true);
                let mut painter = Painter::new();
                for _ in 0..3 {
                    show.picture(time, &mut canvas, &mut grid);
                    painter.encode(&grid, &[]);
                }
                show.picture(time, &mut canvas, &mut grid);
                let more = painter.encode(&grid, &[]).len();
                assert!(more == 0, "{more} bytes at {time} in {kind:?} {colours:?}");
            }
        }
    }
}

#[test]
fn slight_noise_does_not_change_the_characters() {
    // Tones near a border between two characters keep the one they have. A dot
    // that comes out of black is still as good as black and does not count.
    let mut show = Show::new();
    let times = [
        ("Ships", 4.1),
        ("Explosion", 1.6),
        ("Glass bodies", 24.6),
        ("Bars and troll", 34.0),
        ("Lens", 9.0),
        ("Rotozoomer", 12.0),
        ("City", 40.1),
    ]
    .map(|at| moment(&show, at));
    for time in times {
        let mut canvas = Canvas::new(100, 30);
        let mut grid = Grid::new(100, 30, Colours::True, true);
        show.picture(time, &mut canvas, &mut grid);
        let part = show.current(time);
        let before: Vec<char> = grid.cells.iter().map(|cell| cell.glyph).collect();
        for px in &mut canvas.px {
            *px = px.map(|v| v.saturating_add(1));
        }
        show.put(part, &canvas, &mut grid);
        grid.settle();
        let changed = grid
            .cells
            .iter()
            .zip(&before)
            .filter(|(cell, glyph)| cell.glyph != **glyph && **glyph != ' ')
            .count();
        assert!(
            changed < 30,
            "{changed} of 3000 characters change at {time}"
        );
    }
}

#[test]
fn looks_turn_and_say_one_short_plain_line() {
    let mut show = Show::new();
    for i in 0..show.entries.len() {
        let time = show.entries[i].start + 1.0;
        let first = show.line(time);
        let mut lines = vec![first];
        loop {
            show.turn_look(time);
            if show.line(time) == first {
                break;
            }
            lines.push(show.line(time));
        }
        assert!((2..=4).contains(&lines.len()), "{lines:?}");
        for line in lines {
            assert!(
                line.is_ascii() && line.len() <= 78 && line.ends_with('.'),
                "{line}"
            );
            assert!(!line.contains("--") && !line.contains(" - "), "{line}");
        }
    }
}

#[test]
fn mosaic_finds_slopes_with_wedges_and_does_without() {
    // White below a line from the left bottom to the right top.
    let slope = std::array::from_fn(|i| {
        let x = ((i % WIDE) as f32 + 0.5) / WIDE as f32;
        let y = ((i / WIDE) as f32 + 0.5) / HIGH as f32;
        if x + y > 1.0 { WHITE } else { BLACK }
    });
    assert!(wedge(mosaic::best(&slope, true, EMPTY).glyph));
    assert!(ordinary(mosaic::best(&slope, false, EMPTY).glyph));
    let even = mosaic::best(&[[200, 100, 40]; FIELDS], true, EMPTY);
    let near = |a: [u8; 3]| {
        a.iter()
            .zip([200u8, 100, 40])
            .all(|(a, b)| a.abs_diff(b) < 5)
    };
    assert!(near(even.paper) || near(even.ink), "{even:?}");
}

#[test]
fn without_colour_no_colour_is_sent() {
    let mut show = Show::new();
    for kind in [Kind::First, Kind::Second] {
        show.set_looks(kind);
        for time in moments(&show) {
            let mut canvas = Canvas::new(80, 24);
            let mut grid = Grid::new(80, 24, Colours::None, false);
            show.picture(time, &mut canvas, &mut grid);
            let text = String::from_utf8(Painter::new().encode(&grid, &[]).to_vec()).unwrap();
            assert!(!text.contains("8;2;") && !text.contains("8;5;"), "{time}");
        }
    }
}

#[test]
fn a_picture_does_not_depend_on_what_was_shown_before() {
    let mut canvas = Canvas::new(60, 20);
    let mut straight = Show::new();
    let mut jumping = Show::new();
    for time in moments(&jumping) {
        jumping.draw(time + 3.0, &mut canvas);
        jumping.draw(time, &mut canvas);
        let after_jump = canvas.px.clone();
        for step in 0..=35 {
            straight.draw(time - 1.0 + f64::from(step) / 35.0, &mut canvas);
        }
        straight.draw(time, &mut canvas);
        assert!(canvas.px == after_jump, "the pictures at {time} differ");
    }
}

#[test]
fn parts_come_in_order_and_fill_the_show() {
    let show = Show::new();
    assert_eq!(show.entries.len(), 22);
    for (i, entry) in show.entries.iter().enumerate() {
        assert_eq!(show.current(entry.start), i);
        assert_eq!(show.current(entry.start + 1.0), i);
    }
    assert!((show.length - 918.16).abs() < 0.1, "{}", show.length);
    for pair in show.stretches.windows(2) {
        assert!((pair[0].end - pair[1].start).abs() < 1e-9);
    }
}

#[test]
fn music_runs_through_where_the_original_lets_it() {
    let show = Show::new();
    let start = |name| moment(&show, (name, 0.0));
    // From the title on until the cube has gone there is one stretch, and the
    // place in the music is that of the original.
    let same = |time: f64| show.stretches.iter().position(|s| time < s.end);
    assert_eq!(
        same(start("Glass bodies")),
        same(start("Plasma cube") + 28.0)
    );
    for (name, order, row) in [
        ("Circles", 18, 60),
        ("Bars and troll", 24, 63),
        ("Forest scroller", 42, 1),
        ("Plasma", 62, 0),
        ("Plasma cube", 68, 13),
        ("Jumping picture", 96, 57),
        ("City", 18, 0),
    ] {
        let (_, place) = show.position(start(name) + 0.001);
        assert_eq!((place.order, place.row), (order, row), "{name}");
    }
}

#[test]
fn skipping_leads_to_the_same_music_as_playing() {
    let mut played = Player::new(&modules()[1], 0);
    let mut skipped = Player::new(&modules()[1], 0);
    let mut block = vec![0.0f32; 2 * RATE as usize];
    for _ in 0..5 {
        played.render(&mut block);
    }
    skipped.skip(4.5);
    skipped.render(&mut block[..RATE as usize]);
    let mut other = block.clone();
    played.render(&mut block);
    skipped.render(&mut other);
    let most = block
        .iter()
        .zip(&other)
        .fold(0.0f32, |most, (a, b)| most.max((a - b).abs()));
    assert!(most < 0.02, "they differ by {most}");
}

#[test]
fn score_gives_the_lengths_the_tempo_implies() {
    // 64 rows of 6 ticks at 48 ticks a second.
    let score = Score::new(&modules()[0], 0);
    assert!((score.time_of(1, 0) - 8.0).abs() < 0.001);
    let place = score.position(8.5);
    assert_eq!((place.order, place.row), (1, 4));
    // Ticks and seconds agree.
    assert!((score.after_ticks(0.0, 48.0) - 1.0).abs() < 0.01);
}

#[test]
fn music_after_a_seek_is_at_the_right_time_and_not_too_loud() {
    let show = Show::new();
    let mut tape = Tape::new(show.stretches.clone());
    let mut block = [0.0f32; 960];
    for entry in &show.entries {
        tape.seek(entry.start + 0.5);
        assert!((tape.time() - entry.start - 0.5).abs() < 0.05);
        let from = tape.time();
        let mut loudest = 0.0f32;
        for _ in 0..100 {
            tape.render(&mut block);
            loudest = block
                .iter()
                .fold(loudest, |most, value| most.max(value.abs()));
        }
        assert!((tape.time() - from - 48_000.0 / f64::from(RATE)).abs() < 1e-6);
        assert!(loudest < 1.0, "{} peaks at {loudest}", entry.name);
        assert!(
            entry.name == "End" || loudest > 0.02,
            "{} is silent",
            entry.name
        );
    }
}

#[test]
fn private_lines_of_the_module_are_blank() {
    // The original's instrument names 38 to 44 are a home address.
    let data = include_bytes!("../data/music0.s3m");
    let word = |at: usize| usize::from(u16::from_le_bytes([data[at], data[at + 1]]));
    let instruments = 96 + word(32);
    for n in 38..=44 {
        let at = word(instruments + (n - 1) * 2) * 16;
        assert!(
            data[at + 48..at + 76].iter().all(|b| matches!(b, 0 | b' ')),
            "line {n}"
        );
    }
}

#[test]
fn painter_sends_only_what_changed() {
    let mut canvas = Canvas::new(40, 10);
    let mut grid = Grid::new(40, 10, Colours::True, false);
    let mut painter = Painter::new();
    canvas.clear(BLACK);
    crate::cells::blocks(&canvas, &mut grid);
    assert!(!painter.encode(&grid, &[]).is_empty());
    assert!(painter.encode(&grid, &[]).is_empty());
    canvas.px[0..4].fill(WHITE);
    let line = canvas.w;
    for y in 0..canvas.h / 10 {
        canvas.px[y * line..][..line / 40].fill(WHITE);
    }
    crate::cells::blocks(&canvas, &mut grid);
    let text = String::from_utf8(painter.encode(&grid, &[]).to_vec()).unwrap();
    assert_eq!(text.matches('H').count(), 1, "{text:?}");
    let label = Label {
        col: 38,
        row: 9,
        text: "long".into(),
        fg: WHITE,
        bg: BLACK,
    };
    let text = String::from_utf8(painter.encode(&grid, &[label]).to_vec()).unwrap();
    assert!(text.contains("lo") && !text.contains("lon"), "{text:?}");
    painter.forget();
    assert!(painter.encode(&grid, &[]).starts_with(b"\x1b[0m\x1b[2J"));
}

#[test]
fn palette_mode_sends_no_full_colours() {
    let mut show = Show::new();
    let time = moment(&show, ("Plasma", 22.3));
    let mut canvas = Canvas::new(40, 12);
    let mut grid = Grid::new(40, 12, Colours::Palette, false);
    show.picture(time, &mut canvas, &mut grid);
    let text = String::from_utf8(Painter::new().encode(&grid, &[]).to_vec()).unwrap();
    assert!(text.contains("48;5;") && !text.contains("8;2;"));
}

#[test]
#[ignore = "prints time, output and changing characters of every look"]
fn time_pictures() {
    let mut show = Show::new();
    for (cols, rows) in [(80, 24), (100, 30), (200, 60)] {
        for at in MOMENTS {
            let (name, time) = (at.0, moment(&show, at));
            let mut line = format!("{cols}x{rows} {name:15}");
            for kind in KINDS {
                show.set_looks(kind);
                let mut canvas = Canvas::new(cols, rows);
                let mut grid = Grid::new(cols, rows, Colours::True, true);
                let mut painter = Painter::new();
                show.picture(time, &mut canvas, &mut grid);
                painter.encode(&grid, &[]);
                let (mut sent, mut changed) = (0, 0);
                let start = std::time::Instant::now();
                for i in 1..=35 {
                    let before: Vec<char> = grid.cells.iter().map(|c| c.glyph).collect();
                    show.picture(time + f64::from(i) / 35.0, &mut canvas, &mut grid);
                    sent += painter.encode(&grid, &[]).len();
                    changed += grid
                        .cells
                        .iter()
                        .zip(before)
                        .filter(|(c, b)| c.glyph != *b)
                        .count();
                }
                line += &format!(
                    " | {kind:?} {:5.2} ms {:5} kB/s {:4.1}%",
                    start.elapsed().as_secs_f64() / 0.035,
                    sent / 1000,
                    changed as f64 / 35.0 / (cols * rows) as f64 * 100.0
                );
            }
            println!("{line}");
        }
    }
}
