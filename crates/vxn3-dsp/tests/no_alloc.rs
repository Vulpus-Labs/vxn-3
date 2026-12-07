//! The kernels never allocate once built: a counting allocator armed
//! around every kernel's per-sample work.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

use vxn3_dsp::{
    HalfBand, HalfBandDown, HalfBandUp, Hold, Noise, OnePole, Quantiser, Reconstruction, Smoothed,
    StepTable, Svf, blamp, blep,
};

struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

fn count() {
    if ARMED.with(Cell::get) {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
    }
}

// SAFETY: forwards to the system allocator unchanged; only counts.
#[allow(unsafe_code)]
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller's contract, passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        count();
        // SAFETY: the caller's contract, passed on.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count();
        // SAFETY: the caller's contract, passed on.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn no_kernel_allocates_per_sample() {
    let sr = 48_000.0;
    let taps = HalfBand::new();
    let mut s = Smoothed::new(0.0, 5.0, sr);
    let mut one = OnePole::new(1_000.0, sr);
    let mut svf = Svf::new(1_000.0, 2.0, sr);
    let mut noise = Noise::new(3);
    let (mut up, mut down) = (HalfBandUp::new(taps), HalfBandDown::new(taps));
    let table = StepTable::for_rate(sr);
    let mut hold = Hold::<3>::new(11_025.0, sr);
    let quant = [
        Quantiser::new(8, true),
        Quantiser::new(12, false),
        Quantiser::OFF,
    ];
    let mut recon = Reconstruction::new(6, 9_000.0, sr);
    let mut acc = 0.0f32;

    ARMED.with(|a| a.set(true));
    for i in 0..10_000u16 {
        let x = noise.tick();
        s.set(x);
        one.set(500.0 + f32::from(i % 100), sr);
        svf.set(500.0 + f32::from(i % 100), 2.0, sr);
        let (l, h) = one.tick(x);
        let y = svf.tick(x);
        let d = f32::from(i % 10) / 10.0;
        acc += s.tick() + l + h + y.low + y.band + y.high + blep(d).0 + blamp(d).1;
        acc += down.tick(up.tick(x));
        hold.set_clock(5_000.0 + f32::from(i % 300) * 100.0, sr);
        acc += recon.tick(hold.tick(&table, [x, l, h], [false, i % 2 == 0, false], &quant)[0]);
        recon.set(
            2 * usize::from(i % 4),
            4_000.0 + f32::from(i % 50) * 100.0,
            sr,
        );
    }
    one.reset();
    svf.reset();
    up.reset();
    down.reset();
    hold.reset();
    ARMED.with(|a| a.set(false));

    assert!(acc.is_finite());
    assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), 0);
}
