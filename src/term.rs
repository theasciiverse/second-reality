//! The terminal: what it can show, and how it is left.

use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::{cursor, execute, terminal};

use crate::cells::Colours;

/// Full colour when the terminal says so or is known to have it.
pub fn colours() -> Colours {
    let read = |name| std::env::var(name).unwrap_or_default().to_lowercase();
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
