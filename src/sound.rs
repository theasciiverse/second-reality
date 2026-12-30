//! Plays the show's music on a thread of its own and keeps it at the time of
//! the pictures. Without a sound device the show runs in silence.

use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use log::{info, warn};

use crate::s3m::RATE;
use crate::show::{Stretch, Tape};

/// Samples per channel in one block.
const BLOCK: usize = 480;
/// How far the music may be from the pictures before it jumps, in seconds.
const SLACK: f64 = 0.06;
/// Time between handing sound to the device and hearing it.
const DELAY: f64 = 0.05;

struct State {
    /// The show's time at `at`.
    time: f64,
    at: Instant,
    running: bool,
    muted: bool,
    quit: bool,
}

pub struct Sound {
    state: Arc<Mutex<State>>,
    thread: Option<JoinHandle<()>>,
}

impl Sound {
    pub fn start(stretches: Vec<Stretch>) -> Self {
        let state = Arc::new(Mutex::new(State {
            time: 0.0,
            at: Instant::now(),
            running: false,
            muted: false,
            quit: false,
        }));
        let source = Source {
            state: Arc::clone(&state),
            tape: Tape::new(stretches),
            loud: 0.0,
            block: vec![0.0; BLOCK * 2],
        };
        let thread = std::thread::Builder::new()
            .name("sound".into())
            .spawn(move || {
                if let Err(error) = play(source) {
                    warn!("no sound: {error}");
                }
            })
            .ok();
        Self { state, thread }
    }

    fn change(&self, change: impl FnOnce(&mut State)) {
        if let Ok(mut state) = self.state.lock() {
            change(&mut state);
        }
    }

    pub fn sync(&self, time: f64, running: bool, muted: bool) {
        self.change(|state| {
            state.time = time;
            state.at = Instant::now();
            state.running = running;
            state.muted = muted;
        });
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.change(|state| state.quit = true);
        if let Some(thread) = self.thread.take() {
            // A device that hangs must not hold up the end.
            let end = Instant::now() + Duration::from_millis(300);
            while !thread.is_finished() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

struct Source {
    state: Arc<Mutex<State>>,
    tape: Tape,
    /// Volume of the last sample, which moves smoothly to the wanted one.
    loud: f32,
    block: Vec<f32>,
}

impl Source {
    /// The next block of 16-bit samples, or nothing when the show ends.
    fn next(&mut self, out: &mut [i16]) -> bool {
        let (time, running, muted, quit) = match self.state.lock() {
            Ok(state) => {
                let since = if state.running {
                    state.at.elapsed().as_secs_f64()
                } else {
                    0.0
                };
                (
                    state.time + since + DELAY,
                    state.running,
                    state.muted,
                    state.quit,
                )
            }
            Err(_) => return false,
        };
        if quit {
            return false;
        }
        let goal = if running && !muted { 1.0 } else { 0.0 };
        self.block.fill(0.0);
        if running || self.loud > 0.001 {
            if running && (self.tape.time() - time).abs() > SLACK {
                info!("music moves from {:.3} to {time:.3}", self.tape.time());
                self.tape.seek(time);
                self.loud = 0.0;
            }
            self.tape.render(&mut self.block);
        }
        for (value, sample) in out.iter_mut().zip(&self.block) {
            self.loud += (goal - self.loud) * 0.002;
            *value = (soft(sample * self.loud) * 32_000.0) as i16;
        }
        true
    }
}

/// Bends the rare peaks instead of cutting them.
fn soft(value: f32) -> f32 {
    if value.abs() < 0.8 {
        value
    } else {
        value.signum() * (0.8 + 0.2 * ((value.abs() - 0.8) / 0.2).tanh())
    }
}

/// Brings the music to the rate of the device.
#[cfg(any(test, not(target_os = "linux")))]
struct Resample {
    block: [i16; BLOCK * 2],
    used: usize,
    before: [f32; 2],
    after: [f32; 2],
    /// Place between the two, and how far each frame of the device moves it.
    place: f64,
    step: f64,
}

#[cfg(any(test, not(target_os = "linux")))]
impl Resample {
    fn new(rate: u32) -> Self {
        Self {
            block: [0; BLOCK * 2],
            used: BLOCK * 2,
            before: [0.0; 2],
            after: [0.0; 2],
            place: 1.0,
            step: f64::from(RATE) / f64::from(rate.max(1)),
        }
    }

    /// The device's next frame; `more` fills a block or says that it is over.
    fn next(&mut self, mut more: impl FnMut(&mut [i16]) -> bool) -> [f32; 2] {
        while self.place >= 1.0 {
            if self.used == self.block.len() {
                if !more(&mut self.block) {
                    self.block.fill(0);
                }
                self.used = 0;
            }
            self.before = self.after;
            let at = self.used;
            self.after = [at, at + 1].map(|i| f32::from(self.block[i]) / 32_768.0);
            self.used += 2;
            self.place -= 1.0;
        }
        let part = self.place as f32;
        self.place += self.step;
        std::array::from_fn(|i| self.before[i] + (self.after[i] - self.before[i]) * part)
    }
}

#[cfg(target_os = "linux")]
fn play(mut source: Source) -> Result<(), String> {
    let mut device = crate::alsa::Output::open()?;
    info!("sound device open at {RATE} Hz");
    let mut block = [0i16; BLOCK * 2];
    while source.next(&mut block) {
        let mut rest = &block[..];
        while !rest.is_empty() {
            let taken = device.write(rest)?;
            rest = &rest[taken * 2..];
            if taken == 0 {
                if source.state.lock().map_or(true, |state| state.quit) {
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(3));
            }
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn play(mut source: Source) -> Result<(), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no output device")?;
    // The device's own rate and channels: other ones may be refused.
    let usual = device
        .default_output_config()
        .map_err(|error| error.to_string())?;
    let (rate, channels) = (usual.sample_rate(), usize::from(usual.channels()).max(1));
    let config = cpal::StreamConfig {
        channels: usual.channels(),
        sample_rate: rate,
        buffer_size: cpal::BufferSize::Default,
    };
    let state = Arc::clone(&source.state);
    let mut stretch = Resample::new(rate);
    let stream = device
        .build_output_stream(
            config,
            move |out: &mut [f32], _: &_| {
                for frame in out.chunks_mut(channels) {
                    let [left, right] = stretch.next(|block| source.next(block));
                    match frame {
                        [only] => *only = (left + right) / 2.0,
                        [first, second, rest @ ..] => {
                            (*first, *second) = (left, right);
                            rest.fill(0.0);
                        }
                        [] => {}
                    }
                }
            },
            |error| warn!("sound: {error}"),
            None,
        )
        .map_err(|error| error.to_string())?;
    stream.play().map_err(|error| error.to_string())?;
    info!("sound device open at {rate} Hz, {channels} channels");
    while !state.lock().map_or(true, |state| state.quit) {
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_keeps_its_pitch_and_time_at_other_rates() {
        for rate in [22_050, 44_100, 48_000, 96_000, 192_000] {
            let mut stretch = Resample::new(rate);
            let (mut n, mut turns, mut last) = (0u32, 0, 0.0);
            for _ in 0..rate {
                let [left, right] = stretch.next(|block| {
                    for frame in block.chunks_exact_mut(2) {
                        let angle = f64::from(n) / f64::from(RATE) * 441.0 * std::f64::consts::TAU;
                        frame.fill((angle.sin() * 20_000.0) as i16);
                        n += 1;
                    }
                    true
                });
                assert!((left - right).abs() < 1e-6 && left.abs() < 0.62);
                turns += u32::from(last <= 0.0 && left > 0.0);
                last = left;
            }
            assert!((440..=442).contains(&turns), "{turns} turns at {rate}");
        }
    }
}
