//! The ROM's generator never outlives the engines (0075's release build:
//! a host that unloads the plugin while it runs crashes, on Windows). Its
//! own test binary: the ROM is the process's.

use std::time::{Duration, Instant};
use vxn3_engine::Drums;
use vxn3_engine::rom::Rom;

#[test]
fn the_last_engine_stops_the_generator_and_a_new_one_restarts_it() {
    // Dropped at once: the generator is stopped mid-way and joined.
    drop(Drums::new(48_000.0));
    assert!(!Rom::generating(), "no thread is left running");

    // A new engine starts it again, and the ROM arrives.
    let drums = Drums::new(48_000.0);
    let start = Instant::now();
    while Rom::ready().is_none() {
        assert!(
            start.elapsed() < Duration::from_mins(2),
            "the ROM never arrived"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(drums);
    assert!(!Rom::generating(), "joined when the last engine goes");
}
