use std::fmt::Debug;
use std::time::{Duration, Instant};

pub fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let t = Instant::now();
    let r = f();
    (r, t.elapsed())
}

pub fn run<T: Debug>(name: &str, f: impl FnOnce() -> T) -> T {
    let (r, d) = timed(f);
    println!("{name}: {r:?} ({d:?})");
    r
}
