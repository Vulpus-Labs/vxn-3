---
id: "0003"
title: "Engine skeleton: note map, voices, slots"
priority: high
created: 2026-12-07
epic: E001
depends: ["0002"]
---

## Summary

The engine's frame: MIDI notes through the note map to fourteen voices, two slots each, round-robin, with a 2 ms fade for a slot stolen by a third hit (ADR 0001 §2). Blocks, parameter smoothing, the main output. Voices are silent stubs.

## Notes

Body Tune is an offset from each voice's own pitch (the toms' low, mid
and high, the kick's and snare's), which the engine holds per voice: the
parameter table has one default for every voice (0002).

## Acceptance criteria

- [x] A note triggers its voice's next slot; a test shows two overlapping hits both sound and a third fades the oldest.
- [x] No allocation or lock on the audio thread (an allocation-counting test).
- [x] Silent stubs render zeros bit-exactly.

## Close-out (2026-12-07)

`vxn3-engine` now has its frame:

- `NoteMap`: one bit per voice for each MIDI note, rebuilt when a
  voice's Note changes. Two voices may share a note; unmapped notes are
  ignored. MIDI learn is 0025.
- `VoiceState`: three slots, two sounding at once. A third hit fades the
  oldest over 2 ms and starts in the spare slot; hits under 2 ms apart
  cut the fading slot. ADR 0001 §2 now says so. A stub slot sounds for
  its voice's longest layer decay, rendering zeros.
- Level and pan (equal power) per voice, and Master Level, glide through
  `vxn3_dsp::Smoothed` (5 ms). A voice at rest costs nothing.
- Host blocks are rendered in chunks of 64; mono hosts get the mid,
  extra channels zeros.
- `vxn3-params` generates `DEFAULTS`; the engine starts from them.

Tests: slot rotation and the fade, the stub's length, the note map,
bit-exact zeros from every voice at full level, panned, at several
block lengths, and an allocation-counting test (checked to fail when
something allocates) over notes, every parameter and processing.
