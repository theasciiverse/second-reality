//! Characters as pictures: the ones a picture is made of, enlarged. A
//! terminal has one size of type, so a letter that fills several cells is
//! drawn from these, eight dots wide and eight high.

use crate::canvas::Rgb;
use crate::glyphs::Set;
use crate::text::brightness;

/// From light to heavy, in the order of their weight in usual fonts.
const STAMPS: [(char, [u8; 8]); 11] = [
    (' ', [0; 8]),
    ('.', [0, 0, 0, 0, 0, 0x18, 0x18, 0]),
    ('-', [0, 0, 0, 0x7e, 0x7e, 0, 0, 0]),
    (':', [0, 0x18, 0x18, 0, 0, 0x18, 0x18, 0]),
    ('+', [0, 0x18, 0x18, 0x7e, 0x7e, 0x18, 0x18, 0]),
    ('=', [0, 0x7e, 0x7e, 0, 0, 0x7e, 0x7e, 0]),
    ('x', [0, 0xc3, 0x66, 0x3c, 0x3c, 0x66, 0xc3, 0]),
    ('o', [0, 0x3c, 0x66, 0xc3, 0xc3, 0x66, 0x3c, 0]),
    ('X', [0xc3, 0x66, 0x3c, 0x18, 0x3c, 0x66, 0xc3, 0xc3]),
    ('8', [0x3c, 0x66, 0x66, 0x3c, 0x66, 0xc3, 0x66, 0x3c]),
    ('@', [0x3c, 0x66, 0xdb, 0xdb, 0xdf, 0xc0, 0x66, 0x3c]),
];

/// The same characters for the small picture.
pub fn ramp() -> Set {
    Set::ramp(&STAMPS.iter().map(|(char, _)| *char).collect::<String>())
}

/// The number of the stamp for a colour's light.
pub fn stamp(colour: Rgb) -> usize {
    let light = (brightness(colour) * 1.5).min(1.0);
    (light * (STAMPS.len() - 1) as f32 + 0.5) as usize
}

/// How much of stamp `n` covers the place (`x`, `y`) in it, both 0 to 1.
pub fn cover(n: usize, x: f32, y: f32) -> f32 {
    let rows = &STAMPS[n].1;
    // A dot's worth of room around it keeps the letters apart.
    let (x, y) = (x * 9.5 - 1.25, y * 9.5 - 1.25);
    // Whole numbers instead of floor(), which is a call: this runs for every
    // place. Two more keep the numbers above zero, where the cast rounds down.
    let (left, top) = ((x + 2.0) as i32 - 2, (y + 2.0) as i32 - 2);
    let dot = |x: i32, y: i32| {
        let inside = (0..8).contains(&x) && (0..8).contains(&y);
        f32::from(u8::from(
            inside && rows[y as usize] >> (7 - x as usize) & 1 == 1,
        ))
    };
    let (px, py) = (x - left as f32, y - top as f32);
    let upper = dot(left, top) * (1.0 - px) + dot(left + 1, top) * px;
    let lower = dot(left, top + 1) * (1.0 - px) + dot(left + 1, top + 1) * px;
    // Steeper than the mean of the dots, so that slopes stay sharp.
    ((upper * (1.0 - py) + lower * py - 0.5) * 2.5 + 0.5).clamp(0.0, 1.0)
}

/// A colour under a letter, or beside it: `part` tells how far the letters
/// have come out of the picture.
pub fn print(colour: Rgb, cover: f32, part: f32) -> Rgb {
    let gain = 0.3 + cover * 1.05;
    let gain = 1.0 + (gain - 1.0) * part;
    colour.map(|v| (f32::from(v) * gain).min(255.0) as u8)
}
