//! Plays the demo's two Scream Tracker 3 modules.
//!
//! The effects follow the music library the demo was built with: volume
//! slides also run on the first tick of a row, and most effects share one
//! memory per channel.

/// Output rate, Hz.
pub const RATE: u32 = 48_000;
/// Order list entry that marks a place in the music for the pictures.
const MARK: u8 = 254;
const END: u8 = 255;
const CHANNELS: usize = 8;
const ROWS: u8 = 64;
/// Periods of the twelve notes in octave 0.
const NOTES: [u32; 12] = [
    1712, 1616, 1524, 1440, 1356, 1280, 1208, 1140, 1076, 1016, 960, 907,
];

#[derive(Clone, Copy)]
struct Cell {
    note: u8,
    ins: u8,
    vol: u8,
    cmd: u8,
    info: u8,
}

const EMPTY: Cell = Cell {
    note: 255,
    ins: 0,
    vol: 255,
    cmd: 0,
    info: 0,
};

struct Sample {
    data: Vec<f32>,
    loop_start: usize,
    /// End of the loop, or 0 for a sample that plays once.
    loop_end: usize,
    vol: i32,
    c2spd: u32,
}

pub struct Module {
    orders: Vec<u8>,
    speed: u32,
    tempo: u32,
    /// True for the channels on the right.
    right: [bool; CHANNELS],
    samples: Vec<Sample>,
    patterns: Vec<Vec<[Cell; CHANNELS]>>,
}

fn word(d: &[u8], at: usize) -> usize {
    usize::from(d[at]) | usize::from(d[at + 1]) << 8
}

impl Module {
    pub fn load(d: &[u8]) -> Self {
        assert_eq!(&d[44..48], b"SCRM", "not a Scream Tracker 3 module");
        let (orders, instruments, patterns) = (word(d, 32), word(d, 34), word(d, 36));
        let mut slot = [usize::MAX; 32];
        let mut right = [false; CHANNELS];
        for (used, (index, kind)) in d[64..96]
            .iter()
            .enumerate()
            .filter(|(_, kind)| **kind < 16)
            .take(CHANNELS)
            .enumerate()
        {
            slot[index] = used;
            right[used] = *kind >= 8;
        }
        let table = 96 + orders;
        let samples = (0..instruments)
            .map(|n| {
                let at = word(d, table + 2 * n) * 16;
                let head = &d[at..at + 80];
                let from = (word(head, 14) + (usize::from(head[13]) << 16)) * 16;
                let length = if head[0] == 1 { word(head, 16) } else { 0 };
                let looped = head[31] & 1 != 0 && word(head, 24) > word(head, 20);
                Sample {
                    data: d[from..from + length]
                        .iter()
                        .map(|b| (f32::from(*b) - 128.0) / 128.0)
                        .collect(),
                    loop_start: word(head, 20),
                    loop_end: if looped {
                        word(head, 24).min(length)
                    } else {
                        0
                    },
                    vol: i32::from(head[28]),
                    c2spd: word(head, 32) as u32,
                }
            })
            .collect();
        let patterns = (0..patterns)
            .map(|n| {
                let at = word(d, table + 2 * (instruments + n)) * 16;
                let mut rows = vec![[EMPTY; CHANNELS]; usize::from(ROWS)];
                if at == 0 {
                    return rows;
                }
                let mut p = at + 2;
                let mut row = 0;
                while row < rows.len() {
                    let what = d[p];
                    p += 1;
                    if what == 0 {
                        row += 1;
                        continue;
                    }
                    let mut cell = EMPTY;
                    if what & 32 != 0 {
                        (cell.note, cell.ins) = (d[p], d[p + 1]);
                        p += 2;
                    }
                    if what & 64 != 0 {
                        cell.vol = d[p];
                        p += 1;
                    }
                    if what & 128 != 0 {
                        (cell.cmd, cell.info) = (d[p], d[p + 1]);
                        p += 2;
                    }
                    if let Some(place) = rows[row].get_mut(slot[usize::from(what & 31)]) {
                        *place = cell;
                    }
                }
                rows
            })
            .collect();
        Self {
            orders: d[96..table].to_vec(),
            speed: u32::from(d[49]),
            tempo: u32::from(d[50]),
            right,
            samples,
            patterns,
        }
    }
}

#[derive(Clone, Default)]
struct Voice {
    sample: usize,
    playing: bool,
    pos: f64,
    note: u8,
    /// Period without vibrato and arpeggio, the one heard, and the slide's goal.
    period: i32,
    heard: i32,
    goal: i32,
    vol: i32,
    memory: u8,
    slide: u8,
    vibrato: u8,
    wave: i32,
    retrig: u8,
    offset: u8,
    /// Heard volume, which follows `vol` without clicks.
    level: f32,
    cmd: u8,
    info: u8,
    late: Option<Cell>,
}

/// Where the music is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub order: usize,
    pub row: u8,
}

pub struct Player<'m> {
    module: &'m Module,
    voices: Vec<Voice>,
    order: usize,
    row: u8,
    tick: u32,
    speed: u32,
    tempo: u32,
    jump: Option<(usize, u8)>,
    ended: bool,
    /// Samples left in this tick, with the fraction that remains.
    left: f64,
}

impl<'m> Player<'m> {
    pub fn new(module: &'m Module, order: usize) -> Self {
        let mut player = Self {
            module,
            voices: vec![Voice::default(); CHANNELS],
            order,
            row: 0,
            tick: 0,
            speed: module.speed,
            tempo: module.tempo,
            jump: None,
            ended: false,
            left: 0.0,
        };
        player.settle();
        player
    }

    /// Steps over marks in the order list.
    fn settle(&mut self) {
        loop {
            match self.module.orders.get(self.order) {
                Some(&MARK) => self.order += 1,
                None | Some(&END) => {
                    self.ended = true;
                    return;
                }
                Some(_) => return,
            }
        }
    }

    fn tick_seconds(&self) -> f64 {
        2.5 / f64::from(self.tempo)
    }

    fn period(&self, sample: usize, note: u8) -> i32 {
        let c2spd = self.module.samples[sample].c2spd.max(1);
        let base = NOTES[usize::from(note & 15).min(11)];
        (((8363 * 16 * base) >> (note >> 4)) / c2spd) as i32
    }

    fn row_cells(&self) -> [Cell; CHANNELS] {
        let pattern = usize::from(self.module.orders[self.order]);
        self.module
            .patterns
            .get(pattern)
            .map_or([EMPTY; CHANNELS], |rows| rows[usize::from(self.row)])
    }

    fn start(&mut self, v: usize, cell: Cell) {
        if cell.ins > 0 && usize::from(cell.ins) <= self.module.samples.len() {
            let sample = usize::from(cell.ins) - 1;
            self.voices[v].sample = sample;
            self.voices[v].vol = self.module.samples[sample].vol.min(63);
        }
        if cell.note == 254 {
            self.voices[v].playing = false;
        } else if cell.note != 255 {
            let period = self.period(self.voices[v].sample, cell.note);
            let voice = &mut self.voices[v];
            voice.note = cell.note;
            voice.goal = period;
            if cell.cmd != 7 || !voice.playing {
                voice.period = period;
                voice.pos = if cell.cmd == 15 {
                    f64::from(voice.offset) * 256.0
                } else {
                    0.0
                };
                voice.playing = true;
                voice.wave = 0;
                voice.retrig = 0;
                voice.level = 0.0;
            }
        }
        if cell.vol <= 64 {
            self.voices[v].vol = i32::from(cell.vol).min(63);
        }
        self.voices[v].heard = self.voices[v].period;
    }

    fn begin_row(&mut self) {
        for (v, cell) in self.row_cells().into_iter().enumerate() {
            let voice = &mut self.voices[v];
            if cell.info != 0 {
                voice.memory = cell.info;
                if cell.cmd == 15 {
                    voice.offset = cell.info;
                }
            }
            voice.heard = voice.period;
            voice.cmd = cell.cmd;
            voice.info = cell.info;
            voice.late = None;
            if cell.cmd == 19 && cell.info >> 4 == 13 && cell.info & 15 != 0 {
                voice.late = Some(cell);
            } else {
                self.start(v, cell);
            }
            match cell.cmd {
                1 if cell.info > 0 => self.speed = u32::from(cell.info),
                2 => self.jump = Some((usize::from(cell.info), 0)),
                3 => {
                    let row = (cell.info >> 4) * 10 + (cell.info & 15);
                    self.jump = Some((self.order + 1, row.min(ROWS - 1)));
                }
                20 if cell.info > 32 => self.tempo = u32::from(cell.info),
                _ => {}
            }
        }
    }

    fn volume_slide(voice: &mut Voice, first: bool) {
        let info = if voice.info == 0 {
            voice.memory
        } else {
            voice.info
        };
        let (up, down) = (i32::from(info >> 4), i32::from(info & 15));
        let step = if down == 15 && up > 0 {
            if first { up } else { 0 }
        } else if up == 15 && down > 0 {
            if first { -down } else { 0 }
        } else if down > 0 {
            -down
        } else {
            up
        };
        voice.vol = (voice.vol + step).clamp(0, 63);
    }

    fn tone_slide(voice: &mut Voice) {
        let step = i32::from(voice.slide) * 4;
        voice.period = if voice.period < voice.goal {
            (voice.period + step).min(voice.goal)
        } else {
            (voice.period - step).max(voice.goal)
        };
        voice.heard = voice.period;
    }

    fn vibrato(voice: &mut Voice) {
        let angle = f64::from(voice.wave) / 32.0 * std::f64::consts::PI;
        let swing = ((angle.sin() * 255.0) as i32 * i32::from(voice.vibrato & 15)) >> 5;
        voice.heard = voice.period + swing;
        voice.wave = (voice.wave + i32::from(voice.vibrato >> 4)) & 63;
    }

    fn effects(&mut self) {
        let first = self.tick == 0;
        for v in 0..CHANNELS {
            if let Some(cell) = self.voices[v].late {
                if self.tick == u32::from(cell.info & 15) {
                    self.voices[v].late = None;
                    self.start(v, cell);
                }
                continue;
            }
            let arpeggio = match self.tick % 3 {
                1 => self.voices[v].memory >> 4,
                2 => self.voices[v].memory & 15,
                _ => 0,
            };
            let raised = {
                let voice = &self.voices[v];
                let mut note = (voice.note & 15) + arpeggio;
                let mut octave = voice.note >> 4;
                while note >= 12 {
                    note -= 12;
                    octave += 1;
                }
                self.period(voice.sample, octave << 4 | note)
            };
            let voice = &mut self.voices[v];
            match voice.cmd {
                4 => Self::volume_slide(voice, first),
                5 | 6 => {
                    let info = i32::from(if voice.info == 0 {
                        voice.memory
                    } else {
                        voice.info
                    });
                    let step = match (first, info) {
                        (false, ..0xe0) => info * 4,
                        (true, 0xf1..) => (info & 15) * 4,
                        (true, 0xe1..) => info & 15,
                        _ => 0,
                    };
                    voice.period += if voice.cmd == 5 { step } else { -step };
                    voice.period = voice.period.max(64);
                    voice.heard = voice.period;
                }
                7 if !first => {
                    if voice.info != 0 {
                        voice.slide = voice.info;
                    }
                    Self::tone_slide(voice);
                }
                8 if !first => {
                    if voice.info & 0xf0 != 0 {
                        voice.vibrato = voice.info;
                    } else if voice.info != 0 {
                        voice.vibrato = voice.vibrato & 0xf0 | voice.info;
                    }
                    Self::vibrato(voice);
                }
                10 => voice.heard = raised,
                11 if !first => {
                    Self::volume_slide(voice, false);
                    Self::vibrato(voice);
                }
                12 if !first => {
                    Self::volume_slide(voice, false);
                    Self::tone_slide(voice);
                }
                17 => {
                    let info = if voice.info == 0 {
                        voice.memory
                    } else {
                        voice.info
                    };
                    let every = info & 15;
                    if every > 0 && voice.retrig >= every {
                        voice.retrig = 0;
                        voice.pos = 0.0;
                        voice.vol = match info >> 4 {
                            n @ 1..=5 => voice.vol - (1 << (n - 1)),
                            6 => voice.vol * 10 / 16,
                            7 => voice.vol * 8 / 16,
                            n @ 9..=13 => voice.vol + (1 << (n - 9)),
                            14 => voice.vol * 24 / 16,
                            15 => voice.vol * 32 / 16,
                            _ => voice.vol,
                        }
                        .clamp(0, 63);
                    }
                    voice.retrig += 1;
                }
                _ => {}
            }
        }
    }

    /// Does the work of one tick and moves on; returns its length in seconds.
    fn step(&mut self) -> f64 {
        if self.ended {
            return self.tick_seconds();
        }
        if self.tick == 0 {
            self.begin_row();
        }
        self.effects();
        let length = self.tick_seconds();
        self.tick += 1;
        if self.tick >= self.speed {
            self.tick = 0;
            self.row += 1;
            if let Some((order, row)) = self.jump.take() {
                (self.order, self.row) = (order, row);
                self.settle();
            } else if self.row >= ROWS {
                self.row = 0;
                self.order += 1;
                self.settle();
            }
        }
        length
    }

    /// Fills `out` with interleaved stereo samples.
    pub fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let mut done = 0;
        let frames = out.len() / 2;
        while done < frames {
            if self.left < 1.0 {
                self.left += self.step() * f64::from(RATE);
            }
            let count = (self.left as usize).min(frames - done);
            self.left -= count as f64;
            for v in 0..CHANNELS {
                self.mix(v, &mut out[done * 2..(done + count) * 2]);
            }
            done += count;
        }
    }

    /// Goes on by some seconds without a sound; returns the samples passed.
    pub fn skip(&mut self, seconds: f64) -> u64 {
        let wanted = (seconds * f64::from(RATE)).max(0.0) as u64;
        let mut done = 0;
        while done < wanted {
            if self.left < 1.0 {
                self.left += self.step() * f64::from(RATE);
            }
            let count = (self.left as u64).min(wanted - done);
            self.left -= count as f64;
            for voice in &mut self.voices {
                if !voice.playing || voice.heard <= 0 {
                    continue;
                }
                let sample = &self.module.samples[voice.sample];
                voice.pos += step_of(voice.heard) * count as f64;
                let length = sample.loop_end.saturating_sub(sample.loop_start) as f64;
                if sample.loop_end == 0 {
                    voice.playing = voice.pos < sample.data.len() as f64;
                } else if voice.pos >= sample.loop_end as f64 {
                    voice.pos =
                        sample.loop_start as f64 + (voice.pos - sample.loop_end as f64) % length;
                }
            }
            done += count;
        }
        done
    }

    fn mix(&mut self, v: usize, out: &mut [f32]) {
        let voice = &mut self.voices[v];
        if !voice.playing || voice.heard <= 0 {
            return;
        }
        let sample = &self.module.samples[voice.sample];
        let step = step_of(voice.heard);
        let goal = if self.ended {
            0.0
        } else {
            voice.vol as f32 / 64.0
        };
        // The cards of the time put a channel on one side; this keeps a third
        // of it on the other, which is kinder to headphones.
        let (left, right) = if self.module.right[v] {
            (0.3, 0.7)
        } else {
            (0.7, 0.3)
        };
        let last = if sample.loop_end > 0 {
            sample.loop_end
        } else {
            sample.data.len()
        };
        for frame in out.as_chunks_mut::<2>().0 {
            let mut at = voice.pos as usize;
            if at >= last {
                if sample.loop_end == 0 {
                    voice.playing = false;
                    return;
                }
                let length = (sample.loop_end - sample.loop_start) as f64;
                voice.pos =
                    sample.loop_start as f64 + (voice.pos - sample.loop_end as f64) % length;
                at = voice.pos as usize;
            }
            let next = match at + 1 {
                n if n < last => sample.data[n],
                _ if sample.loop_end > 0 => sample.data[sample.loop_start],
                _ => 0.0,
            };
            let part = voice.pos.fract() as f32;
            let value = sample.data[at] + (next - sample.data[at]) * part;
            voice.level += (goal - voice.level) * 0.02;
            frame[0] += value * voice.level * left;
            frame[1] += value * voice.level * right;
            voice.pos += step;
        }
    }
}

/// Places in a sample that a voice of this period passes per output sample.
fn step_of(period: i32) -> f64 {
    14_317_056.0 / f64::from(period) / f64::from(RATE)
}

/// When every row of a module is played, counted from one start order.
pub struct Score {
    rows: Vec<(f64, Position, f64)>,
}

impl Score {
    pub fn new(module: &Module, order: usize) -> Self {
        let mut player = Player::new(module, order);
        let mut rows = Vec::new();
        let (mut time, mut ticks) = (0.0, 0.0);
        // The city's music goes round for ever: ten minutes are enough.
        while !player.ended && time < 600.0 {
            if player.tick == 0 {
                let place = Position {
                    order: player.order,
                    row: player.row,
                };
                rows.push((time, place, ticks));
            }
            time += player.step();
            ticks += 1.0;
        }
        Self { rows }
    }

    /// Seconds until the given row is played for the first time.
    pub fn time_of(&self, order: usize, row: u8) -> f64 {
        self.rows
            .iter()
            .find(|(_, at, _)| at.order == order && at.row >= row || at.order > order)
            .map_or_else(
                || panic!("the music has no {order}:{row}"),
                |(time, ..)| *time,
            )
    }

    /// When the last row of every eight is played, from `from` on: the marks
    /// most parts flash to.
    pub fn beats(&self, from: f64) -> impl Iterator<Item = f64> + '_ {
        self.rows
            .iter()
            .filter(move |(time, at, _)| *time >= from - 1e-6 && at.row % 8 == 7)
            .map(|(time, ..)| *time)
    }

    pub fn position(&self, time: f64) -> Position {
        let next = self.rows.partition_point(|(start, ..)| *start <= time);
        self.rows[next.max(1) - 1].1
    }

    /// Time at which `ticks` more ticks have passed since `from` seconds.
    pub fn after_ticks(&self, from: f64, ticks: f64) -> f64 {
        let first = self
            .rows
            .partition_point(|(start, ..)| *start <= from)
            .max(1)
            - 1;
        let goal = self.rows[first].2 + ticks;
        let last = self
            .rows
            .partition_point(|(_, _, count)| *count <= goal)
            .max(1)
            - 1;
        let row = &self.rows[last];
        let tick = self
            .rows
            .get(last + 1)
            .map_or(0.0, |next| (next.0 - row.0) / (next.2 - row.2));
        row.0 + (goal - row.2) * tick
    }
}
