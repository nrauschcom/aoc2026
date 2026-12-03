//! Checkpoint timing, debug builds only.
//! `util::start()` sets the start point, `util::time("label")` prints the time since then.
//! In release builds `time()` is an empty function and gets optimized away completely.

// Disclaimer: This util was created with AI assistance, not part of the actual AoC solutions

#[cfg(debug_assertions)]
use std::cell::Cell;
#[cfg(debug_assertions)]
use std::time::Instant;

#[cfg(debug_assertions)]
thread_local! {
    /// (start, last checkpoint)
    static CLOCK: Cell<Option<(Instant, Instant)>> = const { Cell::new(None) };
}

/// Called by `util::read_input()`.
#[inline(always)]
pub(crate) fn reset() {
    #[cfg(debug_assertions)]
    {
        let now = Instant::now();
        CLOCK.with(|c| c.set(Some((now, now))));
    }
}

/// Prints the time since `util::read_input()` and since the previous `time()` call (debug only).
#[inline(always)]
pub fn time(label: &str) {
    #[cfg(debug_assertions)]
    {
        let now = Instant::now();
        CLOCK.with(|c| match c.get() {
            Some((start, last)) => {
                eprintln!("[{label}] {:?} (+{:?})", now - start, now - last);
                c.set(Some((start, now)));
            }
            None => eprintln!("[{label}] util::read_input() was not called"),
        });
    }
    #[cfg(not(debug_assertions))]
    let _ = label;
}
