// (Very premature) Optimizations for general input/output handling found on StackOverflow, Reddit and the Rust Forums

use std::io::{Read, Write};
use std::os::fd::FromRawFd;

mod timing;
pub use timing::time;

unsafe extern "C" {
    /// libc _exit terminates the process immediately
    fn _exit(code: i32) -> !;
}

/// Prints "go", reads the puzzle input and automatically starts the timer in debug/benchmark mode.
#[inline(always)]
pub fn read_input<const N: usize>(buf: &mut [u8; N]) -> &[u8] {
    timing::reset();
    let mut lock = std::io::stdout().lock();
    let mut stdin_on_steroids =
        std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(0) });
    writeln!(lock, "go\n").expect("Could not write result.");
    lock.flush()
        .expect("Could not flush stdout in read_input().");

    // fastest way ro read is by using unsafe access to fd 0
    let len = stdin_on_steroids.read(buf).expect("Could not read stdin.");
    debug_assert!(
        len < N,
        "Given input buffer ({N} bytes) is probably too small."
    );
    time("read_input");
    &buf[..len]
}

/// Prints both answers as "part1, part2" to stdout, then records the "solve" checkpoint.
/// Exits the program immediately.
#[inline(always)]
pub fn solve(part1: impl std::fmt::Display, part2: impl std::fmt::Display) {
    time("solve");
    use std::os::fd::FromRawFd;
    let mut buf = [0u8; 128];
    let mut cur = std::io::Cursor::new(&mut buf[..]);
    writeln!(cur, "{part1}, {part2}").expect("Result too long.");
    let n = cur.position() as usize;

    // fastest way ro write is by using unsafe access to fd 1
    let mut stdout_on_steroids =
        std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(1) });
    stdout_on_steroids
        .write_all(&buf[..n])
        .expect("Could not write result.");

    unsafe { _exit(0) }
}
