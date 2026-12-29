//! The demo's own letters.

use crate::canvas::{BLACK, Canvas, Image, Picture, Rgb, View};

/// Height of a letter in lines of the 400-line screen.
const LINES: f32 = 30.0;
/// Letters are enlarged in small windows until they are this many blocks high.
const BLOCKS: f32 = 10.0;
const SPACE: f32 = 16.0;
const GAP: f32 = 2.0;
/// Lines from one line of text to the next.
const PITCH: f32 = 40.0;

pub struct Font {
    sheet: Image,
    letters: Vec<(char, f32, f32)>,
}

/// One centred line: the text and its line on the 400-line screen.
pub type Line = (&'static str, f32);

impl Font {
    /// `colours`: the letters' three shades.
    pub fn new(colours: [Rgb; 3]) -> Self {
        let picture = Picture::load(include_bytes!("../data/font.pic"));
        let px = picture
            .px
            .iter()
            .map(|i| match i & 3 {
                0 => BLACK,
                i => colours[usize::from(i) - 1],
            })
            .collect();
        let map = include_bytes!("../data/font.map");
        let letters = map[2..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| {
                let start = u16::from_le_bytes([c[1], c[2]]);
                (char::from(c[0]), f32::from(start), f32::from(c[3]))
            })
            .collect();
        Self {
            sheet: Image {
                w: picture.w,
                h: picture.h,
                px,
            },
            letters,
        }
    }

    fn letter(&self, wanted: char) -> Option<(f32, f32)> {
        self.letters
            .iter()
            .find(|(letter, ..)| *letter == wanted)
            .map(|(_, start, width)| (*start, *width))
    }

    fn width(&self, text: &str) -> f32 {
        text.chars()
            .map(|c| self.letter(c).map_or(SPACE, |(_, width)| width) + GAP)
            .sum()
    }

    /// Breaks lines wider than `room` at their last space and stacks the
    /// result around the same middle.
    fn broken(&self, lines: &[Line], room: f32) -> Vec<Line> {
        let mut texts = Vec::new();
        for (text, _) in lines {
            match text.rsplit_once(' ') {
                Some((first, rest)) if self.width(text) > room => texts.extend([first, rest]),
                _ => texts.push(*text),
            }
        }
        if texts.len() == lines.len() {
            return lines.to_vec();
        }
        let middle = lines.iter().map(|(_, y)| y).sum::<f32>() / lines.len() as f32;
        let first = middle - (texts.len() - 1) as f32 * PITCH / 2.0;
        (0..)
            .zip(texts)
            .map(|(i, text)| (text, first + i as f32 * PITCH))
            .collect()
    }

    /// Lays lines of text over the picture, `part` of the way to full strength.
    pub fn draw(&self, canvas: &mut Canvas, view: View, lines: &[Line], part: f32) {
        if part <= 0.0 {
            return;
        }
        // Blocks are half a cell high.
        let block = canvas.h as f32 / canvas.rows as f32 / 2.0;
        let line = view.sy / 2.0;
        let wanted = (BLOCKS * block / (LINES * line)).max(1.0);
        let room = canvas.w as f32 * 0.96 / view.sx;
        let lines = &self.broken(lines, room / wanted);
        let widest = lines
            .iter()
            .map(|(text, _)| self.width(text))
            .fold(1.0, f32::max);
        let height = canvas.h as f32 / (lines.len() as f32 * LINES * 1.05 * line);
        let zoom = wanted.min(room / widest).min(height).max(1.0);
        // Thin strokes that share a block with the dark around them are drawn
        // stronger.
        let bold = (block / (zoom * line) / 2.0).clamp(1.0, 1.25);
        let middle = lines.iter().map(|(_, y)| y).sum::<f32>() / lines.len() as f32;
        let pitch = lines
            .windows(2)
            .map(|pair| pair[1].1 - pair[0].1)
            .fold(f32::MAX, f32::min);
        let spread = (LINES * zoom * 1.05 / pitch).max(1.0);
        // Enlarged lines may reach past the window: move them back together.
        let place = |y: f32| middle + (y - middle) * spread + LINES / 2.0;
        let edge = |y: f32| view.y0 + place(y) * line;
        let half = LINES * zoom / 2.0 * line;
        let over = (edge(lines[lines.len() - 1].1) + half - canvas.h as f32).max(0.0);
        let under = (half - edge(lines[0].1)).max(0.0);
        for (text, y) in lines {
            let y = place(*y) + (under - over) / line;
            // Whole blocks keep the letters' feet sharp.
            let top = ((view.y0 + (y - LINES * zoom / 2.0) * line) / block).round() * block;
            let mut x = canvas.w as f32 / 2.0 - self.width(text) * zoom * view.sx / 2.0;
            for c in text.chars() {
                let Some((start, width)) = self.letter(c) else {
                    x += (SPACE + GAP) * zoom * view.sx;
                    continue;
                };
                let (sx, sy) = (zoom * view.sx, zoom * line);
                for py in
                    top.max(0.0) as usize..((top + LINES * sy).max(0.0) as usize).min(canvas.h)
                {
                    for px in x.max(0.0) as usize
                        ..((x + width * sx).ceil().max(0.0) as usize).min(canvas.w)
                    {
                        let u = (px as f32 + 0.5 - x) / sx;
                        let v = (py as f32 + 0.5 - top) / sy;
                        if !(0.0..width).contains(&u) || !(0.0..LINES).contains(&v) {
                            continue;
                        }
                        let ink = self.sheet.sample(start + u, v);
                        let under = &mut canvas.px[py * canvas.w + px];
                        for (value, ink) in under.iter_mut().zip(ink) {
                            let ink = (f32::from(ink) * bold).min(255.0) * part;
                            *value = (ink + f32::from(*value) * (255.0 - ink) / 255.0) as u8;
                        }
                    }
                }
                x += (width + GAP) * sx;
            }
        }
    }
}
