//! The terminal: what it can show, and how it is left.

use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crossterm::{cursor, event, execute, terminal};

use crate::cells::Colours;

/// Full colour when the terminal says so or is known to have it.
pub fn colours() -> Colours {
    let read = |name| std::env::var(name).unwrap_or_default().to_lowercase();
    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        return Colours::None;
    }
    let (says, name) = (read("COLORTERM"), read("TERM"));
    let known = [
        "direct",
        "kitty",
        "ghostty",
        "alacritty",
        "foot",
        "wezterm",
        "contour",
    ];
    if says.contains("truecolor")
        || says.contains("24bit")
        || known.iter().any(|word| name.contains(word))
        || std::env::var_os("WT_SESSION").is_some()
    {
        Colours::True
    } else {
        Colours::Palette
    }
}

/// Whether the terminal is known to draw sextants and wedges by itself, so
/// that the font does not matter.
pub fn wedges() -> bool {
    let read = |name| std::env::var(name).unwrap_or_default().to_lowercase();
    let name = format!("{} {}", read("TERM"), read("TERM_PROGRAM"));
    ["kitty", "ghostty", "foot", "wezterm", "contour"]
        .iter()
        .any(|word| name.contains(word))
        || std::env::var_os("KITTY_WINDOW_ID").is_some()
        || read("VTE_VERSION").parse::<u32>().is_ok_and(|v| v >= 6000)
        || std::env::var_os("WT_SESSION").is_some()
}

/// Waits for input until `end`; an error when the terminal is gone.
/// Crossterm's own wait never comes back from a closed terminal.
pub fn wait(end: Instant) -> io::Result<bool> {
    let left = end.saturating_duration_since(Instant::now());
    #[cfg(unix)]
    {
        if event::poll(Duration::ZERO)? {
            return Ok(true);
        }
        let mut input = libc::pollfd {
            fd: libc::STDIN_FILENO,
            events: libc::POLLIN,
            revents: 0,
        };
        let rounded = left + Duration::from_micros(999);
        // SAFETY: one valid pollfd, and the count says so.
        let ready = unsafe { libc::poll(&mut input, 1, rounded.as_millis() as libc::c_int) };
        if ready < 0 {
            let error = io::Error::last_os_error();
            // A signal: a new size, or the end, which the caller looks for.
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        } else if input.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0 {
            return Err(io::Error::other("the terminal is gone"));
        }
        event::poll(Duration::ZERO)
    }
    #[cfg(not(unix))]
    event::poll(left)
}

/// Ends the program when the terminal has gone and the show does not notice:
/// Crossterm reads for ever if that happens just while it looks for input.
#[cfg(unix)]
fn watch(stop: &AtomicBool) {
    // Time for the show to end by itself.
    let grace = Duration::from_millis(500);
    loop {
        if stop.load(Ordering::Relaxed) {
            // It cannot while it writes to a terminal that does not listen.
            std::thread::sleep(grace);
            std::process::exit(1);
        }
        // Asks for no input, so it only wakes when the terminal goes.
        let mut input = libc::pollfd {
            fd: libc::STDIN_FILENO,
            events: 0,
            revents: 0,
        };
        // SAFETY: one valid pollfd, and the count says so.
        let ready = unsafe { libc::poll(&mut input, 1, 200) };
        if ready > 0 && input.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0 {
            std::thread::sleep(grace);
            std::process::exit(1);
        }
    }
}

/// The full screen without a cursor; dropping it brings the shell's screen
/// back, also after a panic or a signal.
pub struct Screen {
    stop: Arc<AtomicBool>,
}

impl Screen {
    pub fn enter() -> io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        #[cfg(unix)]
        {
            use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
            for signal in [SIGHUP, SIGINT, SIGTERM] {
                signal_hook::flag::register(signal, Arc::clone(&stop))?;
            }
        }
        #[cfg(unix)]
        {
            let stop = Arc::clone(&stop);
            std::thread::spawn(move || watch(&stop));
        }
        let screen = Self { stop };
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            leave();
            before(panic);
        }));
        terminal::enable_raw_mode()?;
        execute!(
            io::stdout(),
            terminal::EnterAlternateScreen,
            cursor::Hide,
            terminal::DisableLineWrap
        )?;
        Ok(screen)
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        leave();
    }
}

fn leave() {
    let mut out = io::stdout();
    let _ = out.write_all(b"\x1b[?2026l\x1b[0m");
    let _ = execute!(
        out,
        terminal::EnableLineWrap,
        cursor::Show,
        terminal::LeaveAlternateScreen
    );
    let _ = terminal::disable_raw_mode();
}
