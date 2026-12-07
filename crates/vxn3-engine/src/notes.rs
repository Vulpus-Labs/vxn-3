//! The note map (ADR 0001 §8): which voices a MIDI note plays. Each
//! voice's Note parameter names its note; notes no voice has are
//! ignored. Two voices may share a note; both play.

use vxn3_params::{Param, Voice, VoiceParam};

/// For each MIDI note, the voices it plays, one bit per voice in
/// [`Voice::ALL`]'s order.
#[derive(Clone, Copy, Debug)]
pub struct NoteMap {
    voices: [u16; 128],
}

const _: () = assert!(Voice::ALL.len() <= 16, "a voice's bit must fit in u16");

impl NoteMap {
    /// The map the parameter `values` (indexed by `ParamIndex`) describe.
    #[must_use]
    pub fn new(values: &[f32]) -> Self {
        let mut map = Self { voices: [0; 128] };
        map.rebuild(values);
        map
    }

    /// Rebuild from the parameter `values`: after any voice's Note
    /// changes. Fourteen reads; no allocation.
    pub fn rebuild(&mut self, values: &[f32]) {
        self.voices = [0; 128];
        for v in Voice::ALL {
            let i = Param::Voice(v, VoiceParam::Note).index().0 as usize;
            self.voices[note_of(values[i])] |= 1 << v.position();
        }
    }

    /// The voices `key` plays.
    pub fn voices(&self, key: u8) -> impl Iterator<Item = Voice> {
        let bits = self.voices[usize::from(key & 0x7F)];
        Voice::ALL
            .into_iter()
            .filter(move |v| bits & (1 << v.position()) != 0)
    }
}

/// A Note parameter's plain value as a MIDI note.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn note_of(value: f32) -> usize {
    value.round().clamp(0.0, 127.0) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use vxn3_params::DEFAULTS;

    #[test]
    fn the_defaults_are_the_general_midi_drum_map() {
        let map = NoteMap::new(&DEFAULTS);
        let one = |key| map.voices(key).collect::<Vec<_>>();
        assert_eq!(one(36), [Voice::Kick]);
        assert_eq!(one(38), [Voice::Snare]);
        assert_eq!(one(42), [Voice::ClosedHat]);
        assert_eq!(one(75), [Voice::Claves]);
        assert!(one(60).is_empty());
    }

    #[test]
    fn two_voices_may_share_a_note() {
        let mut values = DEFAULTS;
        values[Param::Voice(Voice::Clap, VoiceParam::Note).index().0 as usize] = 38.0;
        let map = NoteMap::new(&values);
        assert_eq!(
            map.voices(38).collect::<Vec<_>>(),
            [Voice::Snare, Voice::Clap]
        );
        assert!(map.voices(39).next().is_none());
    }
}
