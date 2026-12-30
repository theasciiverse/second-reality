//! The picture a part of the demo draws into: square pixels, several of them
//! under every block of a terminal cell, so edges come out smooth.

use crate::parts::Kind;

pub type Rgb = [u8; 3];

pub const BLACK: Rgb = [0; 3];
pub const WHITE: Rgb = [255; 3];

/// Converts the demo's colour levels (0 to 63).
pub fn vga(level: i32) -> u8 {
    let level = level.clamp(0, 63);
    (level * 255 / 63) as u8
}

/// `from` at 0, `to` at 1.
pub fn blend(from: Rgb, to: Rgb, part: f32) -> Rgb {
    let part = part.clamp(0.0, 1.0);
    std::array::from_fn(|i| {
        let (a, b) = (f32::from(from[i]), f32::from(to[i]));
        (a + (b - a) * part + 0.5) as u8
    })
}

/// Places the original's screen on the canvas. The original's coordinates
/// count 320 columns and 200 lines on a 4:3 screen.
#[derive(Clone, Copy)]
pub struct View {
    pub x0: f32,
    pub y0: f32,
    pub sx: f32,
    pub sy: f32,
}

impl View {
    /// Moves the picture's upper and lower edge to whole blocks, so that no
    /// half-dark line is left beside the borders.
    fn snapped(mut self, top: f32, bottom: f32, block: usize) -> Self {
        let block = block.max(1) as f32;
        let snap = |line: f32| ((self.y0 + line * self.sy) / block).round() * block;
        let (from, to) = (snap(top), snap(bottom));
        if to > from {
            self.sy = (to - from) / (bottom - top);
            self.y0 = from - top * self.sy;
        }
        self
    }

    pub fn at(&self, x: f32, y: f32) -> [f32; 2] {
        [self.x0 + x * self.sx, self.y0 + y * self.sy]
    }

    /// The original's coordinates of a canvas pixel's centre.
    pub fn back(&self, x: usize, y: usize) -> [f32; 2] {
        [
            (x as f32 + 0.5 - self.x0) / self.sx,
            (y as f32 + 0.5 - self.y0) / self.sy,
        ]
    }
}

#[derive(Clone)]
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Rgb>,
    /// Lit dots instead of blocks: two across and four down per cell.
    pub dots: bool,
    pub cols: usize,
    pub rows: usize,
    pub kind: Kind,
    /// For looks made of characters: what a pixel belongs to (0: nothing in particular), lines
    /// as the number of their colour, and stars.
    pub marks: Vec<u16>,
    pub lines: Vec<u8>,
    pub line_colours: Vec<Rgb>,
    pub stars: Vec<(f32, f32, Rgb)>,
}

impl Canvas {
    pub fn new(cols: usize, rows: usize) -> Self {
        // Four by eight pixels per cell, two by four in very large windows.
        let fine = if cols * rows > 12_000 { 2 } else { 4 };
        let (w, h) = (cols * fine, rows * fine * 2);
        Self {
            w,
            h,
            px: vec![BLACK; w * h],
            dots: false,
            cols,
            rows,
            kind: Kind::First,
            marks: vec![0; w * h],
            lines: vec![0; w * h],
            line_colours: Vec::new(),
            stars: Vec::new(),
        }
    }

    pub fn clear(&mut self, colour: Rgb) {
        self.dots = false;
        self.px.fill(colour);
        self.marks.fill(0);
        self.lines.fill(0);
        self.line_colours.clear();
        self.stars.clear();
    }

    /// Canvas pixels across and down in a cell.
    pub fn cell(&self) -> (usize, usize) {
        (self.w / self.cols, self.h / self.rows)
    }

    /// Whether the part's own letters will be made of the picture.
    pub fn letters(&self) -> bool {
        matches!(self.kind, Kind::First | Kind::Second)
    }

    /// The number of a colour for `line`.
    pub fn line_colour(&mut self, colour: Rgb) -> u8 {
        self.line_colours.push(colour);
        self.line_colours.len().min(255) as u8
    }

    /// A line for the looks made of characters.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], colour: u8) {
        let long = (b[0] - a[0]).abs().max((b[1] - a[1]).abs());
        if long.is_nan() || long >= 100_000.0 {
            return;
        }
        for i in 0..=long as usize {
            let part = i as f32 / long.max(1.0);
            let x = a[0] + (b[0] - a[0]) * part;
            let y = a[1] + (b[1] - a[1]) * part;
            if x >= 0.0 && y >= 0.0 && (x as usize) < self.w && (y as usize) < self.h {
                self.lines[y as usize * self.w + x as usize] = colour;
            }
        }
    }

    /// Shows the original's lines `top` to `bottom` as large as they fit.
    pub fn view(&self, top: f32, bottom: f32) -> View {
        let lines = (bottom - top) * 1.2;
        let scale = (self.h as f32 / lines).min(self.w as f32 / 320.0);
        self.placed(scale, top, bottom)
            .snapped(top, bottom, self.h / self.rows.max(1) / 2)
    }

    fn placed(&self, scale: f32, top: f32, bottom: f32) -> View {
        let sy = scale * 1.2;
        View {
            x0: self.w as f32 / 2.0 - 160.0 * scale,
            y0: self.h as f32 / 2.0 - (top + bottom) / 2.0 * sy,
            sx: scale,
            sy,
        }
    }

    /// Fills the canvas with `colour`, called with every place in the
    /// original's coordinates; places without a colour stay as they are.
    pub fn paint(&mut self, view: View, colour: impl Fn([f32; 2]) -> Option<Rgb>) {
        // In large windows, where one pixel of the original covers several
        // here, every second place is enough.
        let step = if view.sx > 1.9 { 2 } else { 1 };
        for y in (0..self.h).step_by(step) {
            for x in (0..self.w).step_by(step) {
                let Some(colour) = colour(view.back(x, y)) else {
                    continue;
                };
                let end = (x + step).min(self.w);
                for line in y..(y + step).min(self.h) {
                    self.px[line * self.w + x..line * self.w + end].fill(colour);
                }
            }
        }
    }

    pub fn fade(&mut self, to: Rgb, part: f32) {
        if part <= 0.0 {
            return;
        }
        // One table per colour channel: this runs over whole pictures.
        let table: [[u8; 256]; 3] = std::array::from_fn(|channel| {
            std::array::from_fn(|value| blend([value as u8; 3], [to[channel]; 3], part)[0])
        });
        for px in &mut self.px {
            *px = std::array::from_fn(|i| table[i][usize::from(px[i])]);
        }
    }

    /// Calls `draw` with the canvas line and the pixel range inside a polygon
    /// for every line it crosses.
    pub fn scan(&self, corners: &[[f32; 2]], mut draw: impl FnMut(usize, usize, usize)) {
        let (mut top, mut bottom) = (f32::MAX, f32::MIN);
        for [_, y] in corners {
            top = top.min(*y);
            bottom = bottom.max(*y);
        }
        let first = (top - 0.5).ceil().max(0.0) as usize;
        let last = (bottom - 0.5).ceil().clamp(0.0, self.h as f32) as usize;
        for line in first..last {
            let y = line as f32 + 0.5;
            let (mut left, mut right) = (f32::MAX, f32::MIN);
            for (i, a) in corners.iter().enumerate() {
                let b = corners[(i + 1) % corners.len()];
                if (a[1] <= y) == (b[1] <= y) {
                    continue;
                }
                let x = a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                left = left.min(x);
                right = right.max(x);
            }
            let from = (left - 0.5).ceil().clamp(0.0, self.w as f32) as usize;
            let to = (right - 0.5).ceil().clamp(0.0, self.w as f32) as usize;
            if from < to {
                draw(line, from, to);
            }
        }
    }
}

/// A picture with 256 colours from the original.
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub palette: [[u8; 3]; 256],
    pub px: Vec<u8>,
}

impl Picture {
    pub fn load(d: &[u8]) -> Self {
        assert_eq!(&d[..4], b"PIC1");
        let (w, h) = (
            usize::from(u16::from_le_bytes([d[4], d[5]])),
            usize::from(u16::from_le_bytes([d[6], d[7]])),
        );
        let mut palette = [[0; 3]; 256];
        for (entry, rgb) in palette.iter_mut().zip(d[8..776].as_chunks::<3>().0) {
            *entry = *rgb;
        }
        Self {
            w,
            h,
            palette,
            px: d[776..776 + w * h].to_vec(),
        }
    }

    pub fn colour(&self, index: u8) -> Rgb {
        self.palette[usize::from(index)].map(|v| vga(i32::from(v)))
    }

    pub fn rgb(&self) -> Image {
        Image {
            w: self.w,
            h: self.h,
            px: self.px.iter().map(|i| self.colour(*i)).collect(),
        }
    }
}

/// A picture in full colour.
#[derive(Clone)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Rgb>,
}

impl Image {
    /// The colour at a place given in the picture's pixels, smoothed; the
    /// border's colours go on outside.
    pub fn sample(&self, x: f32, y: f32) -> Rgb {
        let x = (x - 0.5).clamp(0.0, (self.w - 1) as f32);
        let y = (y - 0.5).clamp(0.0, (self.h - 1) as f32);
        let (left, top) = (x as usize, y as usize);
        let (right, below) = ((left + 1).min(self.w - 1), (top + 1).min(self.h - 1));
        // Whole numbers and no calls of fract(): this is the busiest place.
        let part = |v: f32, whole: usize| ((v - whole as f32) * 256.0) as u32;
        let (px, py) = (part(x, left), part(y, top));
        let at = |x: usize, y: usize| self.px[y * self.w + x];
        let (a, b, c, d) = (
            at(left, top),
            at(right, top),
            at(left, below),
            at(right, below),
        );
        std::array::from_fn(|i| {
            let mix = |l: u8, r: u8| u32::from(l) * (256 - px) + u32::from(r) * px;
            ((mix(a[i], b[i]) * (256 - py) + mix(c[i], d[i]) * py + 32_768) >> 16) as u8
        })
    }
}
