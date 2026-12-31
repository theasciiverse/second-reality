//! Shares the lines of a picture among the processor's cores.

use std::sync::OnceLock;
use std::thread;

/// More threads than this gain nothing: they would wait for the terminal.
const MOST: usize = 4;
/// Pictures with fewer places than this are done before a thread has started.
const SMALL: usize = 4_000;

fn cores() -> usize {
    static CORES: OnceLock<usize> = OnceLock::new();
    *CORES.get_or_init(|| thread::available_parallelism().map_or(1, |n| n.get().min(MOST)))
}

/// Calls `work` with the number of every line and that line of `a` and `b`,
/// which both have `wide` places a line. The order of the lines is open.
pub fn lines<A: Send, B: Send>(
    a: &mut [A],
    b: &mut [B],
    wide: usize,
    work: impl Fn(usize, &mut [A], &mut [B]) + Sync,
) {
    let wide = wide.max(1);
    let high = a.len() / wide;
    let count = if a.len() < SMALL { 1 } else { cores() };
    let band = high.div_ceil(count).max(1);
    let run = |first: usize, a: &mut [A], b: &mut [B]| {
        let lines = a.chunks_exact_mut(wide).zip(b.chunks_exact_mut(wide));
        for (i, (a, b)) in lines.enumerate() {
            work(first + i, a, b);
        }
    };
    let mut bands = a
        .chunks_mut(band * wide)
        .zip(b.chunks_mut(band * wide))
        .enumerate();
    let Some((_, own)) = bands.next() else { return };
    thread::scope(|scope| {
        for (n, (a, b)) in bands {
            let run = &run;
            scope.spawn(move || run(n * band, a, b));
        }
        run(0, own.0, own.1);
    });
}
