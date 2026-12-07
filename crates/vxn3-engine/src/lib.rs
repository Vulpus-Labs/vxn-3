//! vxn-3's engine (ADR 0001): the drum machine's sound. It sees only
//! silkscreen's bridge and `vxn3-dsp`, and runs on the audio thread, so
//! it never allocates or locks: everything is built in [`Drums::new`].
//!
//! For now it is silent: the voices come with E002.

use silkscreen_bridge::{Engine, NoteEvent, ParamIndex};

/// The drum machine. Build it with [`Drums::new`] at the host's sample
/// rate, off the audio thread.
#[derive(Debug)]
pub struct Drums {
    sample_rate: f32,
}

impl Drums {
    /// An engine at `sample_rate`.
    #[must_use]
    pub fn new(sample_rate: f32) -> Self {
        Self { sample_rate }
    }

    /// The sample rate it was built for.
    #[must_use]
    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }
}

impl Engine for Drums {
    fn set_param(&mut self, _index: ParamIndex, _value: f32) {}

    fn note(&mut self, _event: NoteEvent) {}

    fn process(&mut self, channels: &mut [&mut [f32]]) {
        for ch in channels.iter_mut() {
            ch.fill(0.0);
        }
    }

    fn reset(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_silent_for_now() {
        let mut e = Drums::new(48_000.0);
        e.note(NoteEvent::On {
            channel: 0,
            key: 36,
            velocity: 1.0,
        });
        let (mut l, mut r) = (vec![1.0; 256], vec![1.0; 256]);
        e.process(&mut [&mut l, &mut r]);
        assert!(l.iter().chain(&r).all(|&s| s == 0.0));
    }
}
