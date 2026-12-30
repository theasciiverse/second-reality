//! The characters the demo is drawn with, by what they cover of a cell.
//! `tools/glyphs.py` measured them in the usual monospace fonts; blocks and
//! shades cover what their definition says.

use std::sync::OnceLock;

/// A cell's fields across and down in the measurements.
pub const WIDE: usize = 4;
pub const HIGH: usize = 8;
pub const FIELDS: usize = WIDE * HIGH;

/// What a character covers of every field, 0 to 1.
#[derive(Clone)]
pub struct Glyph {
    pub char: char,
    pub weight: f32,
    pub fields: [f32; FIELDS],
    /// Scaled to length one, to compare shapes without their weight.
    pub shape: [f32; FIELDS],
}

impl Glyph {
    fn new(char: char, fields: [f32; FIELDS]) -> Self {
        let length = fields.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
        Self {
            char,
            weight: fields.iter().sum::<f32>() / FIELDS as f32,
            fields,
            shape: fields.map(|v| v / length),
        }
    }
}

const SHADES: [(char, f32); 4] = [('░', 0.25), ('▒', 0.5), ('▓', 0.75), ('█', 1.0)];

fn all() -> &'static [Glyph] {
    static ALL: OnceLock<Vec<Glyph>> = OnceLock::new();
    ALL.get_or_init(|| {
        let data = include_bytes!("../data/glyphs.dat");
        let mut out: Vec<Glyph> = data[4..]
            .as_chunks::<{ 4 + FIELDS }>()
            .0
            .iter()
            .map(|entry| {
                let code = u32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]);
                let fields = std::array::from_fn(|i| f32::from(entry[4 + i]) / 255.0);
                Glyph::new(char::from_u32(code).expect("a character"), fields)
            })
            .collect();
        out.extend(SHADES.map(|(char, cover)| Glyph::new(char, [cover; FIELDS])));
        out
    })
}

/// The measurements of `char`. Only characters that were measured may be used.
pub fn glyph(char: char) -> &'static Glyph {
    all()
        .iter()
        .find(|glyph| glyph.char == char)
        .unwrap_or_else(|| panic!("{char:?} was not measured"))
}

/// Some characters to choose from.
pub struct Set {
    pub glyphs: Vec<&'static Glyph>,
}

impl Set {
    pub fn new(chars: &str) -> Self {
        Self {
            glyphs: chars.chars().map(glyph).collect(),
        }
    }

    /// The same, sorted from light to heavy.
    pub fn ramp(chars: &str) -> Self {
        let mut set = Self::new(chars);
        set.glyphs.sort_by(|a, b| a.weight.total_cmp(&b.weight));
        set
    }

    /// The character whose weight is `level` of the heaviest one's. `nudge`,
    /// between -0.5 and 0.5, dithers between neighbours; `old` stays until
    /// the level has clearly left it.
    pub fn tone(&self, level: f32, nudge: f32, old: char) -> &'static Glyph {
        let most = self.glyphs[self.glyphs.len() - 1].weight;
        let wanted = level.clamp(0.0, 1.0) * most;
        let gap = |i: usize| {
            let next = (i + 1).min(self.glyphs.len() - 1);
            let last = i.saturating_sub(1);
            (self.glyphs[next].weight - self.glyphs[last].weight) / (next - last).max(1) as f32
        };
        let mut best = (f32::MAX, 0);
        for (i, glyph) in self.glyphs.iter().enumerate() {
            let away = (glyph.weight - wanted - nudge * gap(i)).abs();
            let stay = if glyph.char == old { gap(i) * 0.5 } else { 0.0 };
            if away - stay < best.0 {
                best = (away - stay, i);
            }
        }
        self.glyphs[best.1]
    }
}

/// Ordered dither over four by four cells, -0.5 to 0.5.
pub fn dither(col: usize, row: usize) -> f32 {
    const ORDER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (f32::from(ORDER[row % 4][col % 4]) - 7.5) / 16.0
}
