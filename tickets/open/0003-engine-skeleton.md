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

- [ ] A note triggers its voice's next slot; a test shows two overlapping hits both sound and a third fades the oldest.
- [ ] No allocation or lock on the audio thread (an allocation-counting test).
- [ ] Silent stubs render zeros bit-exactly.
