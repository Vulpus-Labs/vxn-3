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

- [x] The ROM is identical on every load (hashed in a test).
- [x] Playback at ±24 semitones with aliasing below −80 dB (measured), before degradation.
- [x] No allocation on the audio thread.
- [x] Velocity layers differ in spectrum, not only level: at matched loudness, the hard layer's energy above 4 kHz exceeds the soft layer's (measured, per hit).
- [x] Velocity → PCM, a voice parameter declared at the end of the voice list (ledger blessed): at 0 the middle layer plays at every velocity, bit-identical; at 100 % velocity crossfades the two nearest layers, with no step between adjacent velocities (measured).
- [x] With Variation at 0 one variant plays every time; above 0 the variants follow 0030's per-voice PRNG.
- [x] The ROM's memory and load time measured at the chosen counts, on the M3, recorded in ADR 0001 §3; the counts revised there if either is unreasonable.

## Close-out (2026-12-07)

- `vxn3-dsp`: `Resampler`, a Kaiser-windowed sinc (24 taps, β 9) stretched by the rate above 1. `tests/resample.rs`: over −24…+24 st and source tones 397 Hz–16 kHz, alias products below 18 kHz are under −95.7 dB at worst; the passband is flat within 0.001 dB to 16 kHz; rate 1 at whole positions reads the source bit-exact.
- `vxn3-engine/src/rom.rs`: the ROM, 8 hits × 3 velocity layers × 4 variants, synthesised from fixed seeds, band-limited to 16 kHz, trimmed at −100 dB, generated once per process (`OnceLock`) when the first engine is built. **15.2 MB, 0.83 s on the M3**; counts kept (ADR 0001 §3).
- `tests/rom.rs`: two generations are bit-identical, and the hash is pinned on ARM64 macOS. For every hit and variant, the hard layer has a larger share of its energy above 4 kHz than the soft layer. For variant 0, soft/middle/hard: kick −51.9/−40.7/−32.7 dB, snare −18.6/−14.6/−10.1, tom −39.9/−33.7/−27.9, crash −13.5/−11.1/−9.0. The jingle, nearly all highs, differs least (−0.9/−0.8/−0.6).
- `pcm.rs` and `voice.rs`: a slot plays its `PcmHit`, read through the resampler at Tune + PCM Tune; PCM Decay is a T60 envelope. Velocity → PCM (`velocity_pcm`, id 64 of each voice, ledger blessed) maps velocity onto the layers. At 0 every velocity renders bit-identical. At 100 % soft and hard differ by −5.7 dB, the worst adjacent MIDI velocity step is −42.7 dB, and across the middle layer −77.5 dB (`tests/pcm.rs`). At Variation 0 variant 0 always plays; above 0 it's another variant than the last, from the PRNG, reset at transport start. The last fix was found by `tests/variation.rs`.
- The stub is gone: a hit ends when its body, noise and PCM have all ended. The no-allocation test covers the PCM voices at their defaults.
- The dev profile now optimises `vxn3-dsp` and `vxn3-engine`. ROM generation took 4.9 s unoptimised. Optimisation also changed results (LLVM fuses `sin` and `cos`): the claves golden differed between debug and release from sample 11. Debug and release now render identically; goldens re-blessed.
- For the kit review (0028): the ROM's hits are sketches, to be voiced by ear; WAVs of every sound can be dumped with `VXN3_ROM_DUMP=<dir> cargo test -p vxn3-engine --test rom dump`.
