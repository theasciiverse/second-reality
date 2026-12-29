use crate::canvas::{BLACK, Canvas, WHITE};
use crate::cells::{Colours, Label, Painter};
use crate::s3m::{RATE, Score};
use crate::show::{Show, Tape, modules};

const SIZES: [(usize, usize); 7] = [
    (80, 24),
    (100, 30),
    (20, 8),
    (200, 60),
    (30, 60),
    (200, 10),
    (1, 1),
];

#[test]
fn every_part_draws_at_every_size() {
    let mut show = Show::new();
    for (n, (cols, rows)) in SIZES.into_iter().enumerate() {
        let mut canvas = Canvas::new(cols, rows);
        let mut painter = Painter::new(Colours::Palette);
        // Another offset for every size, so the sizes see other moments.
        let mut time = n as f64 * 0.37;
        while time < show.length + 1.0 {
            show.draw(time, &mut canvas);
            painter.encode(&canvas, &[]);
            time += 2.9;
        }
    }
}

#[test]
fn a_picture_does_not_depend_on_what_was_shown_before() {
    let mut canvas = Canvas::new(60, 20);
    let mut straight = Show::new();
    let mut jumping = Show::new();
    for time in [
        55.0, 98.0, 106.0, 128.0, 140.0, 148.0, 160.0, 184.0, 215.0, 250.0, 286.0,
    ] {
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
    assert_eq!(show.entries.len(), 9);
    for (i, entry) in show.entries.iter().enumerate() {
        assert_eq!(show.current(entry.start), i);
        assert_eq!(show.current(entry.start + 1.0), i);
    }
    assert!((show.length - 298.59).abs() < 0.1, "{}", show.length);
    for pair in show.stretches.windows(2) {
        assert!((pair[0].end - pair[1].start).abs() < 1e-9);
    }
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
    let mut painter = Painter::new(Colours::True);
    canvas.clear(BLACK);
    assert!(!painter.encode(&canvas, &[]).is_empty());
    assert!(painter.encode(&canvas, &[]).is_empty());
    canvas.px[0..4].fill(WHITE);
    let line = canvas.w;
    for y in 0..canvas.h / 10 {
        canvas.px[y * line..][..line / 40].fill(WHITE);
    }
    let text = String::from_utf8(painter.encode(&canvas, &[]).to_vec()).unwrap();
    assert_eq!(text.matches('H').count(), 1, "{text:?}");
    let label = Label {
        col: 38,
        row: 9,
        text: "long".into(),
        fg: WHITE,
        bg: BLACK,
    };
    let text = String::from_utf8(painter.encode(&canvas, &[label]).to_vec()).unwrap();
    assert!(text.contains("lo") && !text.contains("lon"), "{text:?}");
    painter.forget();
    assert!(painter.encode(&canvas, &[]).starts_with(b"\x1b[0m\x1b[2J"));
}

#[test]
fn palette_mode_sends_no_full_colours() {
    let mut show = Show::new();
    let mut canvas = Canvas::new(40, 12);
    show.draw(190.0, &mut canvas);
    let mut painter = Painter::new(Colours::Palette);
    let text = String::from_utf8(painter.encode(&canvas, &[]).to_vec()).unwrap();
    assert!(text.contains("48;5;") && !text.contains("8;2;"));
}

#[test]
#[ignore = "prints how long pictures take"]
fn time_pictures() {
    let mut show = Show::new();
    for (cols, rows) in [(100, 30), (200, 60)] {
        for (name, time) in [
            ("text", 17.0),
            ("titles", 63.0),
            ("ships", 98.0),
            ("film", 105.6),
            ("logo", 112.0),
            ("glass", 140.0),
            ("dots", 162.0),
            ("plasma", 190.0),
            ("cube", 225.0),
            ("city", 274.0),
            ("end", 294.0),
        ] {
            let mut canvas = Canvas::new(cols, rows);
            let mut painter = Painter::new(Colours::True);
            show.draw(time, &mut canvas);
            let (mut draw, mut encode) = (0.0, 0.0);
            for i in 0..35 {
                let start = std::time::Instant::now();
                show.draw(time + f64::from(i) / 35.0, &mut canvas);
                draw += start.elapsed().as_secs_f64();
                let start = std::time::Instant::now();
                painter.encode(&canvas, &[]);
                encode += start.elapsed().as_secs_f64();
            }
            println!(
                "{cols}x{rows} {name:7} draw {:6.2} ms, encode {:6.2} ms",
                draw / 0.035,
                encode / 0.035
            );
        }
    }
}
