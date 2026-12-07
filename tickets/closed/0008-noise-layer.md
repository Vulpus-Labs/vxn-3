---
id: "0008"
title: "Noise layer and snappy"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003", "0030"]
---

## Summary

White noise (xorshift, per-voice seed) through a TPT band-pass or high-pass, with its own envelope. Snappy sets the layer's level and decay against the body (ADR 0001 §3).

## Acceptance criteria

- [x] Filter mode, cutoff, resonance, level, decay and snappy work.
- [x] Noise is deterministic per voice seed: a bit-exact render test.
- [x] With Variation (0030) at 0 the noise restarts from its seed on each hit: two hits render bit-identical. Above 0 it runs on across hits, and a render from transport start is still bit-exact.

## Close-out (2026-12-07)

- `crates/vxn3-engine/src/noise.rs`: `NoiseHit` (xorshift noise, TPT state-variable filter, envelope) per slot; `NoiseCtl` per block from the voice's glides (cutoff in octaves, level, decay, Snappy). ADR 0001 §3 records the mappings.
- `tests/noise.rs`: the band-pass peaks at Noise Tune moved by Tune (2020, 4000 and 3060 Hz against 2000, 4000 and 3000; 1 % search grid); a 10 kHz high-pass lifts the crossings to 15.2 kHz; T60 299.3 ms against 300 at Snappy 0, 0.5 and 1 with the decay set to cancel it; Snappy ±12.03/−12.06 dB; a seed renders bit-exact twice; a layer off at the strike is bit-silent.
- `tests/variation.rs` now covers the noise: at Variation 0 sixteen hits are bit-identical; above 0 they differ and two renders from transport start are bit-exact.
- A hit ends when its body and noise reach −100 dB and the PCM stub (only if PCM Level is on) has run its decay. The body tests turn the noise off; the goldens are re-blessed, and clap and tambourine join them.
- For the kit review (0028): at the defaults (Noise Level 0 dB) snare, crash and open hat peak at 0 to +1.5 dBFS at full velocity; levels want settling there. The bursts are 0009.
