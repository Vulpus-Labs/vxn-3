//! The note map (ADR 0001 §8): which voices a MIDI note plays. Each
//! voice's Note parameter names its note; notes no voice has are
//! ignored. Two voices may share a note; both play.
//!
//! A pitched voice's Pitch Channel (ADR 0004 §1) takes its channel from
//! the map: any note on it plays the voices pitched there, at the note's
//! pitch, and no other.

use vxn3_params::{Param, Voice, VoiceParam};

/// For each MIDI note, the voices it plays, one bit per voice in
/// [`Voice::ALL`]'s order.
#[derive(Clone, Copy, Debug)]
pub struct NoteMap {
    voices: [u16; 128],
    /// For each MIDI channel (0-based), the voices pitched on it.
    channels: [u16; 16],
}

const _: () = assert!(Voice::ALL.len() <= 16, "a voice's bit must fit in u16");

impl NoteMap {
    /// The map the parameter `values` (indexed by `ParamIndex`) describe.
    #[must_use]
    pub fn new(values: &[f32]) -> Self {
        let mut map = Self {
            voices: [0; 128],
            channels: [0; 16],
        };
        map.rebuild(values);
        map
    }

    /// Rebuild from the parameter `values`: after any voice's Note or
    /// Pitch Channel changes. Twenty-eight reads; no allocation.
    pub fn rebuild(&mut self, values: &[f32]) {
        self.voices = [0; 128];
        self.channels = [0; 16];
        for v in Voice::ALL {
            let i = Param::Voice(v, VoiceParam::Note).slot();
            self.voices[note_of(values[i])] |= 1 << v.position();
            let c = Param::Voice(v, VoiceParam::PitchChannel).slot();
            if let Some(channel) = channel_of(values[c]) {
                self.channels[channel] |= 1 << v.position();
            }
        }
    }

    /// The voices `key` plays.
    pub fn voices(&self, key: u8) -> impl Iterator<Item = Voice> {
        members(self.voices[usize::from(key & 0x7F)])
    }

    /// The voices pitched on MIDI `channel` (0-based); none if no voice
    /// is, when the note map plays.
    pub fn pitched(&self, channel: u8) -> impl Iterator<Item = Voice> {
        members(self.channels[usize::from(channel & 0x0F)])
    }

    /// Whether any voice is pitched on MIDI `channel`.
    #[must_use]
    pub fn is_pitched(&self, channel: u8) -> bool {
        self.channels[usize::from(channel & 0x0F)] != 0
    }
}

/// The voices whose bits are set in `bits`.
fn members(bits: u16) -> impl Iterator<Item = Voice> {
    Voice::ALL
        .into_iter()
        .filter(move |v| bits & (1 << v.position()) != 0)
}

/// A Pitch Channel's plain value as a 0-based MIDI channel; `None` for
/// Off (position 0).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn channel_of(value: f32) -> Option<usize> {
    match value.round().clamp(0.0, 16.0) as usize {
        0 => None,
        p => Some(p - 1),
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
    fn no_channel_is_pitched_by_default() {
        let map = NoteMap::new(&DEFAULTS);
        assert!((0..16).all(|c| !map.is_pitched(c)));
    }

    #[test]
    fn a_voice_is_pitched_on_the_channel_it_names() {
        let mut values = DEFAULTS;
        for (v, c) in [
            (Voice::Kick, 2.0),
            (Voice::LowTom, 3.0),
            (Voice::MidTom, 4.0),
            (Voice::HighTom, 5.0),
        ] {
            values[Param::Voice(v, VoiceParam::PitchChannel).slot()] = c;
        }
        let map = NoteMap::new(&values);
        let on = |c| map.pitched(c).collect::<Vec<_>>();
        assert_eq!(on(1), [Voice::Kick]);
        assert_eq!(on(2), [Voice::LowTom]);
        assert_eq!(on(3), [Voice::MidTom]);
        assert_eq!(on(4), [Voice::HighTom]);
        assert!(!map.is_pitched(0));
        assert!(!map.is_pitched(9));
    }

    #[test]
    fn two_voices_may_share_a_note() {
        let mut values = DEFAULTS;
        values[Param::Voice(Voice::Clap, VoiceParam::Note).slot()] = 38.0;
        let map = NoteMap::new(&values);
        assert_eq!(
            map.voices(38).collect::<Vec<_>>(),
            [Voice::Snare, Voice::Clap]
        );
        assert!(map.voices(39).next().is_none());
    }
}
