//! The ROM loads on a thread of its own: building the engine doesn't
//! wait for it, hits before it's done play without their PCM layers,
//! and hits after play with them. One test, alone in its binary, so
//! nothing else has loaded the ROM first.

use std::time::Instant;

use silkscreen_bridge::Engine;
use vxn3_engine::{Drums, rom::Rom};
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

/// The rim with only its PCM layer, dry: `n` samples of one hit.
fn pcm_hit(e: &mut Drums, len: usize) -> Vec<f32> {
    e.set_param(Param::Global(Global::ReturnLevel).index(), -60.0);
    let p = |v| Param::Voice(Voice::Rim, v).index();
    e.set_param(p(VoiceParam::BodyLevel), -60.0);
    e.set_param(p(VoiceParam::NoiseLevel), -60.0);
    e.set_param(p(VoiceParam::PcmLevel), 0.0);
    e.hit(Voice::Rim, 1.0);
    let (mut left, mut right) = (vec![0.0; len], vec![0.0; len]);
    for (l, r) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        e.process(&mut [l, r]);
    }
    left
}

#[test]
fn the_rom_loads_without_holding_up_the_engine() {
    let t = Instant::now();
    let mut e = Drums::new(SR);
    let built = t.elapsed();
    assert!(
        !Drums::rom_ready(),
        "built in {built:?}, the ROM already there"
    );
    assert!(pcm_hit(&mut e, 4_800).iter().all(|&s| s == 0.0));

    Rom::get();
    let loaded = t.elapsed();
    assert!(Drums::rom_ready());
    println!("engine built in {built:?}; ROM loaded {loaded:?} after");
    assert!(built * 10 < loaded, "{built:?} against {loaded:?}");
    // The same engine picks it up at its next hit.
    assert!(pcm_hit(&mut e, 4_800).iter().any(|&s| s != 0.0));
}
