---
id: "0010"
title: "PCM layer: a generated ROM, played at tune"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003", "0030"]
---

## Summary

A tiny ROM of hits generated at load from fixed seeds (snare, rim, clap, tom, crash, ride and jingle hits, 48 kHz, full quality), off the audio thread into fixed buffers. A voice plays its chosen hit with band-limited interpolation at a rate set by tune (ADR 0001 §3).

Each hit is rendered as three velocity layers × four variants. A velocity layer changes the strike (harder: more noise, brighter excitation, faster attack); a variant changes the seeds and nudges the strike. Velocity → PCM picks the layer, crossfading the two nearest; Variation (0030) steps through the variants (ADR 0001 §3, §8).

## Acceptance criteria

- [ ] The ROM is identical on every load (hashed in a test).
- [ ] Playback at ±24 semitones with aliasing below −80 dB (measured), before degradation.
- [ ] No allocation on the audio thread.
- [ ] Velocity layers differ in spectrum, not only level: at matched loudness, the hard layer's energy above 4 kHz exceeds the soft layer's (measured, per hit).
- [ ] Velocity → PCM, a voice parameter declared at the end of the voice list (ledger blessed): at 0 the middle layer plays at every velocity, bit-identical; at 100 % velocity crossfades the two nearest layers, with no step between adjacent velocities (measured).
- [ ] With Variation at 0 one variant plays every time; above 0 the variants follow 0030's per-voice PRNG.
- [ ] The ROM's memory and load time measured at the chosen counts, on the M3, recorded in ADR 0001 §3; the counts revised there if either is unreasonable.
