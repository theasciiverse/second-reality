//! Tests of circles, bars, forest, lens, turning and jumping picture.

use super::moment;
use crate::canvas::{BLACK, Canvas, WHITE};
use crate::parts::Kind;
use crate::parts::forest::LETTER;
use crate::show::Show;

/// The canvas at a moment of a part, in the look of plain blocks.
fn plain(show: &mut Show, name: &str, after: f64) -> Canvas {
    let mut canvas = Canvas::new(80, 25);
    show.set_looks(Kind::Blocks);
    show.draw(moment(show, (name, after)), &mut canvas);
    canvas
}

fn lit(canvas: &Canvas) -> usize {
    canvas.px.iter().filter(|px| **px != BLACK).count()
}

#[test]
fn circles_end_in_white_where_the_bars_begin() {
    let mut show = Show::new();
    let first = moment(&show, ("Bars and troll", 0.0));
    let start = moment(&show, ("Circles", 0.0));
    let canvas = plain(&mut show, "Circles", first - start - 0.05);
    assert!(canvas.px.iter().all(|px| *px == WHITE));
}

#[test]
fn letters_of_the_forest_climb_and_leaves_stay() {
    let mut show = Show::new();
    let count = |canvas: &Canvas, kind: std::ops::Range<u16>| {
        canvas.marks.iter().filter(|m| kind.contains(m)).count()
    };
    let one = plain(&mut show, "Forest scroller", 8.0);
    let two = plain(&mut show, "Forest scroller", 12.0);
    assert!(count(&one, LETTER..LETTER + 21) > 400);
    assert_eq!(count(&one, 2..3), count(&two, 2..3));
    // The farther letters go up the hill, the more of the text has passed.
    let last = |canvas: &Canvas| *canvas.marks.iter().max().expect("marks");
    assert!(last(&two) > last(&one));
}

#[test]
fn the_glass_leaves_the_rest_of_the_picture_alone() {
    let mut show = Show::new();
    let before = plain(&mut show, "Lens", 5.0);
    let with = plain(&mut show, "Lens", 9.0);
    let pairs = before.px.iter().zip(&with.px);
    let changed = pairs.filter(|(a, b)| a != b).count() as f64 / before.px.len() as f64;
    assert!((0.05..0.3).contains(&changed), "{changed}");
}

#[test]
fn the_turning_begins_and_ends_in_white() {
    let mut show = Show::new();
    let light = |canvas: &Canvas| {
        let sum: usize = canvas.px.iter().flatten().map(|v| usize::from(*v)).sum();
        sum / canvas.px.len() / 3
    };
    assert!(light(&plain(&mut show, "Rotozoomer", 0.0)) > 200);
    assert!(light(&plain(&mut show, "Rotozoomer", 1.0)) < 100);
    let canvas = plain(&mut show, "Rotozoomer", 29.0);
    assert!(canvas.px.iter().all(|px| *px == WHITE));
}

#[test]
fn the_jumping_picture_comes_to_rest() {
    let mut show = Show::new();
    let squeezed = lit(&plain(&mut show, "Jumping picture", 1.55));
    let one = plain(&mut show, "Jumping picture", 9.0);
    let two = plain(&mut show, "Jumping picture", 11.0);
    assert!(one.px == two.px);
    // It is 184 of the screen's 320 columns wide, over the full height.
    let row = &one.px[one.w * (one.h / 2)..][..one.w];
    let wide = row.iter().filter(|px| **px != BLACK).count() as f64;
    let view = one.view(0.0, 200.0);
    assert!((wide / f64::from(view.sx) - 184.0).abs() < 4.0, "{wide}");
    assert!(squeezed < lit(&one), "{squeezed}");
}

#[test]
fn letters_come_out_of_the_turning_picture_close_up() {
    let mut show = Show::new();
    let mut same = |after: f64| {
        let time = moment(&show, ("Rotozoomer", after));
        let [one, two] = [Kind::First, Kind::Mosaic].map(|kind| {
            show.set_looks(kind);
            let mut canvas = Canvas::new(80, 24);
            show.draw(time, &mut canvas);
            canvas.px
        });
        one == two
    };
    assert!(!same(3.0));
    assert!(same(16.0));
}
