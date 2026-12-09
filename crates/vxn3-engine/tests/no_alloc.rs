//! The engine never allocates on the audio thread: a counting allocator
//! armed around notes, parameter changes and processing.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::Drums;
use vxn3_params::{COUNT, DEFAULTS, Param, Voice, VoiceParam};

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
fn the_audio_thread_never_allocates() {
    let mut e = Box::new(Drums::loaded(48_000.0));
    let (mut l, mut r) = (vec![0.0; 4096], vec![0.0; 4096]);
    // Every voice on its own pair too (multi-out).
    let mut outs = vec![vec![0.0f32; 4096]; vxn3_engine::OUTPUT_CHANNELS];
    let indices: Vec<_> = (0..COUNT)
        .filter_map(|i| Param::from_index(silkscreen_bridge::ParamIndex(u32::try_from(i).unwrap())))
        .collect();

    ARMED.with(|a| a.set(true));
    for round in 0..4u8 {
        for key in 30..=80 {
            e.note(NoteEvent::On {
                channel: 9,
                key,
                velocity: 0.9,
            });
        }
        for &p in &indices {
            e.set(p, DEFAULTS[p.slot()]);
        }
        e.set(
            Param::Voice(Voice::Kick, VoiceParam::Note),
            f32::from(30 + round),
        );
        e.process(&mut [&mut l[..4096], &mut r[..4096]]);
        e.process(&mut [&mut l[..37], &mut r[..37]]);
        let mut all: [&mut [f32]; vxn3_engine::OUTPUT_CHANNELS] =
            std::array::from_fn(|_| &mut [][..]);
        for (c, o) in all.iter_mut().zip(outs.iter_mut()) {
            *c = &mut o[..1000];
        }
        e.process(&mut all);
    }
    e.reset();
    ARMED.with(|a| a.set(false));

    assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), 0);
}
