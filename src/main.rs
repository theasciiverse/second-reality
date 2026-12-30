//! Second Reality by Future Crew (1993), played in the terminal.

#[cfg(target_os = "linux")]
mod alsa;
mod canvas;
mod cells;
mod font;
mod glyphs;
mod mosaic;
mod parts;
mod s3m;
mod scene;
mod show;
mod sound;
mod term;
#[cfg(test)]
mod tests;
mod text;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use log::{debug, info};

use canvas::Canvas;
use cells::{Colours, Label, Painter};
use parts::Kind;
use show::Show;
use sound::Sound;
use text::Grid;

const USAGE: &str = "\
Second Reality by Future Crew (1993), played in the terminal

Usage: second-reality [options]

Options:
  --part <n>            Start at part 1 to 9
  --mute                Start without sound (m turns it on)
  --no-sound            Never open a sound device
  --colours true|256|none
                        Colours to use (default: what the terminal reports)
  --fps <n>             Pictures per second, 5 to 70 (default 35)
  --look 1|2|mosaic|blocks
                        Start with this look where a part has it; t turns
                        through the looks of a part, 1 is the chosen one
  --mosaic on|off       Whether the font has sextants and wedges (default:
                        what is known of the terminal; off uses quadrants)
  --font-test           Show a few of them and stop
  --still <s> <c>x<r>   Print the picture at <s> seconds for a window of
                        <c> by <r> cells and stop
  --wav <file>          Write the music to a file and stop
  --list                List the parts with their times and stop
  -h, --help            Show this help
  -V, --version         Show the version

Keys: space pause, left and right other part, Tab part list, 1 to 9 part,
t technique, i what it is and why, m sound, q quit

RUST_LOG=debug writes a log to standard error, or to second-reality.log in the
folder for temporary files when standard error is the terminal.
";

const HINT: &str = "space pause  left/right part  Tab list  t technique  i why  m sound  q quit";
/// Seconds the keys are shown at the start.
const HINT_TIME: f64 = 10.0;
const INK: [u8; 3] = [224, 228, 244];
const DIM: [u8; 3] = [120, 124, 140];
const PAPER: [u8; 3] = [16, 16, 28];
const CHOSEN: [u8; 3] = [64, 72, 128];
const SMALLEST: (u16, u16) = (20, 8);

struct Options {
    part: usize,
    muted: bool,
    sound: bool,
    colours: Colours,
    fps: f64,
    kind: Kind,
    wedges: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("second-reality: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut options = Options {
        part: 1,
        muted: false,
        sound: true,
        colours: term::colours(),
        fps: 35.0,
        kind: Kind::First,
        wedges: term::wedges(),
    };
    let mut still = None;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        let mut value = || arguments.next().ok_or(format!("{argument} needs a value"));
        match argument.as_str() {
            "--part" => options.part = number(&value()?, 1.0, 9.0)? as usize,
            "--mute" => options.muted = true,
            "--no-sound" => options.sound = false,
            "--colours" | "--colors" => {
                options.colours = match value()?.as_str() {
                    "true" => Colours::True,
                    "256" => Colours::Palette,
                    "none" => Colours::None,
                    other => return Err(format!("unknown colours {other:?}")),
                }
            }
            "--look" => {
                options.kind = match value()?.as_str() {
                    "1" => Kind::First,
                    "2" => Kind::Second,
                    "mosaic" => Kind::Mosaic,
                    "blocks" => Kind::Blocks,
                    other => return Err(format!("unknown look {other:?}")),
                }
            }
            "--mosaic" => {
                options.wedges = match value()?.as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("--mosaic is on or off, not {other:?}")),
                }
            }
            "--font-test" => {
                print!("{}", mosaic::font_test());
                return Ok(());
            }
            "--fps" => options.fps = number(&value()?, 5.0, 70.0)?,
            "--still" => {
                let time = number(&value()?, 0.0, 3600.0)?;
                let size = value()?;
                let (cols, rows) = size.split_once('x').ok_or("the size looks like 80x24")?;
                still = Some((time, number(cols, 1.0, 1000.0)?, number(rows, 1.0, 500.0)?));
            }
            "--wav" => return write_wav(&value()?),
            "--list" => {
                let show = Show::new();
                for (i, entry) in show.entries.iter().enumerate() {
                    println!("{} {:8.3} {}", i + 1, entry.start, entry.name);
                }
                println!("  {:8.3}", show.length);
                return Ok(());
            }
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("second-reality {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            other => return Err(format!("unknown option {other:?}, try --help")),
        }
    }
    if let Some((time, cols, rows)) = still {
        let mut canvas = Canvas::new(cols as usize, rows as usize);
        let mut grid = Grid::new(canvas.cols, canvas.rows, options.colours, options.wedges);
        let mut show = Show::new();
        show.set_looks(options.kind);
        // One picture before, so that the characters have settled.
        show.picture((time - 1.0 / options.fps).max(0.0), &mut canvas, &mut grid);
        show.picture(time, &mut canvas, &mut grid);
        let mut painter = Painter::new();
        let text = painter.encode(&grid, &[]);
        return io::stdout().write_all(text).map_err(|e| e.to_string());
    }
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return Err("this needs a terminal".into());
    }
    let log = start_log();
    let result = play(&options).map_err(|error| error.to_string());
    if let Some(path) = log {
        eprintln!("log: {}", path.display());
    }
    result
}

fn number(text: &str, least: f64, most: f64) -> Result<f64, String> {
    text.parse()
        .ok()
        .filter(|value| (least..=most).contains(value))
        .ok_or(format!("{text:?} is not a number from {least} to {most}"))
}

/// Logs to standard error unless that is the terminal the show plays in.
fn start_log() -> Option<std::path::PathBuf> {
    std::env::var_os("RUST_LOG")?;
    let mut builder = env_logger::Builder::from_default_env();
    builder.format_timestamp_millis();
    let mut path = None;
    if io::stderr().is_terminal() {
        let name = std::env::temp_dir().join("second-reality.log");
        let file = std::fs::File::create(&name).ok()?;
        builder.target(env_logger::Target::Pipe(Box::new(file)));
        path = Some(name);
    }
    builder.init();
    path
}

fn write_wav(path: &str) -> Result<(), String> {
    let show = Show::new();
    let mut tape = show::Tape::new(show.stretches.clone());
    let mut data = Vec::new();
    let mut block = [0.0; 960];
    let mut peak = 0.0f32;
    while tape.time() < show.length {
        tape.render(&mut block);
        for value in block {
            peak = peak.max(value.abs());
            data.extend(((value.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
        }
    }
    let mut out = Vec::from(*b"RIFF");
    out.extend((data.len() as u32 + 36).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    out.extend(s3m::RATE.to_le_bytes());
    out.extend((s3m::RATE * 4).to_le_bytes());
    out.extend(b"\x04\0\x10\0data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    std::fs::write(path, out).map_err(|error| format!("{path}: {error}"))?;
    println!("peak {peak:.3}");
    Ok(())
}

struct Stage {
    show: Show,
    /// Time in the show at `since`.
    time: f64,
    since: Instant,
    paused: bool,
    muted: bool,
    /// The chosen line while the part list is open.
    list: Option<usize>,
    hint: f64,
    /// Show what the part is made of.
    telling: bool,
    sound: Option<Sound>,
}

impl Stage {
    fn now(&self) -> f64 {
        let since = if self.paused {
            0.0
        } else {
            self.since.elapsed().as_secs_f64()
        };
        (self.time + since).min(self.show.length)
    }

    fn sync(&self) {
        if let Some(sound) = &self.sound {
            let over = self.now() >= self.show.length;
            sound.sync(self.now(), !self.paused && !over, self.muted);
        }
    }

    fn jump(&mut self, part: usize) {
        self.time = self.show.entries[part].start;
        self.since = Instant::now();
        self.paused = false;
        info!("part {} at {:.3}", self.show.entries[part].name, self.time);
        self.sync();
    }

    fn pause(&mut self, paused: bool) {
        self.time = self.now();
        self.since = Instant::now();
        self.paused = paused;
        self.sync();
    }

    /// Returns true to quit.
    fn key(&mut self, key: KeyEvent) -> bool {
        let last = self.show.entries.len() - 1;
        let current = self.show.current(self.now());
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return true,
            KeyCode::Char('q' | 'Q') => return true,
            KeyCode::Esc if self.list.is_some() => self.list = None,
            KeyCode::Tab | KeyCode::Char('l' | 'L') => {
                self.list = if self.list.is_some() {
                    None
                } else {
                    Some(current)
                };
            }
            KeyCode::Up if self.list.is_some() => {
                self.list = self.list.map(|line| line.checked_sub(1).unwrap_or(last));
            }
            KeyCode::Down if self.list.is_some() => {
                self.list = self
                    .list
                    .map(|line| if line == last { 0 } else { line + 1 });
            }
            KeyCode::Enter if self.list.is_some() => {
                if let Some(line) = self.list.take() {
                    self.jump(line);
                }
            }
            KeyCode::Char(digit @ '1'..='9') => {
                self.list = None;
                self.jump((digit as usize - '1' as usize).min(last));
            }
            KeyCode::Char(' ' | 'p' | 'P') => {
                if self.now() >= self.show.length {
                    self.jump(0);
                } else {
                    self.pause(!self.paused);
                }
            }
            KeyCode::Char('m' | 'M') => {
                self.muted = !self.muted;
                self.sync();
            }
            KeyCode::Char('t' | 'T') => {
                let now = self.now();
                self.show.turn_look(now);
                info!("look: {}", self.show.line(now));
            }
            KeyCode::Char('i' | 'I') => self.telling = !self.telling,
            KeyCode::Right => self.jump((current + 1).min(last)),
            KeyCode::Left => {
                // Early in a part this goes to the one before, later to its start.
                let early = self.now() - self.show.entries[current].start < 2.0;
                self.jump(if early {
                    current.saturating_sub(1)
                } else {
                    current
                });
            }
            _ => {}
        }
        false
    }

    fn labels(&self, now: f64, cols: usize, rows: usize) -> Vec<Label> {
        let mut labels = Vec::new();
        let mut line = |row: usize, text: String, fg, bg| {
            let col = cols.saturating_sub(text.chars().count()) / 2;
            labels.push(Label {
                col,
                row,
                text,
                fg,
                bg,
            });
        };
        if let Some(chosen) = self.list {
            let show = &self.show;
            let current = show.current(now);
            let top = rows.saturating_sub(show.entries.len() + 2) / 2;
            line(top, format!(" {:<25} ", "Second Reality"), INK, PAPER);
            for (i, entry) in show.entries.iter().enumerate() {
                let mark = if i == current { '>' } else { ' ' };
                let clock = entry.start as u32;
                let text = format!(
                    " {mark}{} {:<16} {:>2}:{:02} ",
                    i + 1,
                    entry.name,
                    clock / 60,
                    clock % 60
                );
                let paper = if i == chosen { CHOSEN } else { PAPER };
                line(top + 1 + i, text, INK, paper);
            }
            line(
                top + show.entries.len() + 1,
                format!(" {:<25} ", "Enter play   Tab close"),
                DIM,
                PAPER,
            );
        } else if self.paused {
            line(rows - 1, " paused ".into(), INK, PAPER);
        } else if self.telling {
            for (i, text) in wrapped(self.show.line(now), cols).iter().rev().enumerate() {
                line(
                    (rows - 1).saturating_sub(i),
                    format!(" {text} "),
                    INK,
                    PAPER,
                );
            }
        } else if now < self.hint {
            let text = if HINT.len() <= cols {
                HINT
            } else {
                "Tab list   q quit"
            };
            line(rows - 1, text.into(), DIM, canvas::BLACK);
        }
        labels
    }
}

/// Breaks a line at blanks so that it fits, with a blank at both ends.
fn wrapped(text: &str, cols: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let last = lines.last_mut().expect("never empty");
        if !last.is_empty() && last.len() + word.len() + 3 > cols {
            lines.push(word.into());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    lines
}

fn play(options: &Options) -> io::Result<()> {
    let mut show = Show::new();
    show.set_looks(options.kind);
    let sound = options.sound.then(|| Sound::start(show.stretches.clone()));
    let first = options.part - 1;
    let mut stage = Stage {
        hint: if first == 0 { HINT_TIME } else { 0.0 },
        show,
        time: 0.0,
        since: Instant::now(),
        paused: false,
        muted: options.muted,
        list: None,
        telling: false,
        sound,
    };
    let screen = term::Screen::enter()?;
    let mut painter = Painter::new();
    let mut canvas = Canvas::new(1, 1);
    let mut grid = Grid::new(1, 1, options.colours, options.wedges);
    let mut out = io::stdout();
    let every = Duration::from_secs_f64(1.0 / options.fps);
    let (mut size, mut done) = ((0, 0), false);
    let (mut sent, mut pictures, mut report) = (0, 0, Instant::now());
    info!(
        "colours {:?}, {} pictures per second",
        options.colours, options.fps
    );
    stage.jump(first);
    let mut next = Instant::now();
    loop {
        while term::wait(next)? {
            let event = event::read()?;
            debug!("input {event:?}");
            match event {
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    if stage.key(key) {
                        return Ok(());
                    }
                }
                Event::Resize(..) => painter.forget(),
                _ => {}
            }
        }
        if screen.stopped() {
            info!("stopped by a signal");
            return Ok(());
        }
        let window = crossterm::terminal::size()?;
        if window != size {
            info!("window {}x{}", window.0, window.1);
            size = window;
            canvas = Canvas::new(usize::from(size.0.max(1)), usize::from(size.1.max(1)));
            grid = Grid::new(canvas.cols, canvas.rows, options.colours, options.wedges);
            painter.forget();
        }
        let now = stage.now();
        if now >= stage.show.length && !done {
            info!("the show is over");
            stage.list = Some(0);
            stage.sync();
        }
        done = now >= stage.show.length;
        if size.0 < SMALLEST.0 || size.1 < SMALLEST.1 {
            grid.cells.fill(text::EMPTY);
        } else {
            stage.show.picture(now, &mut canvas, &mut grid);
        }
        let labels = stage.labels(now, canvas.cols, canvas.rows);
        let text = painter.encode(&grid, &labels);
        if !text.is_empty() {
            out.write_all(b"\x1b[?2026h")?;
            out.write_all(text)?;
            out.write_all(b"\x1b[?2026l")?;
            out.flush()?;
            sent += text.len() + 16;
        }
        pictures += 1;
        let passed = report.elapsed().as_secs_f64();
        if passed >= 1.0 {
            let (module, place) = stage.show.position(now);
            debug!(
                "time {now:.2} part {} music {module} at {}:{} paused {} muted {} \
                 {:.1} pictures and {:.0} kB per second",
                stage.show.entries[stage.show.current(now)].name,
                place.order,
                place.row,
                stage.paused,
                stage.muted,
                f64::from(pictures) / passed,
                sent as f64 / passed / 1000.0,
            );
            (sent, pictures, report) = (0, 0, Instant::now());
        }
        // A slow terminal loses pictures, not time.
        next = (next + every).max(Instant::now());
    }
}
