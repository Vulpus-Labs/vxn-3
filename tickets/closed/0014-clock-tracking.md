---
id: "0014"
title: "Degradation: the voice clock tracks tune; per-layer switches"
priority: high
created: 2026-12-07
epic: E003
depends: ["0013", "0011"]
---

## Summary

Each voice's stage wired in: its clock a base rate times the voice tune's ratio raised to the track amount, shared by its layers; per layer, on or off, bits, companding, the input filter and the envelope position (degrade then envelope, or envelope then degrade) (ADR 0001 §5).

## Notes

Since 0012 a voice's slots share its DAC: the slots' layers are summed
layer by layer before the hold, as one machine voice would play two
overlapping hits. "Degrade, then envelope" can't then put each slot's
envelope after the DAC. The hold is linear, so only the quantiser
cares: quantising `x · env` with a step scaled by `env` is `env · q(x)`,
noise that dies with the hit. With two slots sounding, the step could
follow the louder slot's envelope (the noise follows the dominant hit).
Settle it here; the alternative, a DAC per slot, doubles the stage's
worst case.

## Acceptance criteria

- [x] At 100% track, pitching a voice down an octave halves its clock (measured); at 0% the clock holds.
- [x] A voice's degraded layers step on the same clock edges (a test).
- [x] The two envelope positions measurably differ in the tail's noise.
- [x] A kit with every stage on stays within 0004's budget.

## Close-out (2026-12-07)

- The running clock: Clock × 2^(Tune × Track / 12) × Variation's jitter, recomputed on Tune, Track or Clock changes. The input filter and a tracking reconstruction filter follow it. `tests/clock.rs`: on a 50 Hz sine at Clock 8 kHz, the hold's first image is at 7950 Hz at Tune 0; at Tune −12 it's at 3975 Hz at full track (the clock halved), 5632 Hz at half track and 7975 Hz at none. The images a clock doesn't make sit near −180 dB.
- Same clock edges: one hold serves a voice's three layers. `a_voices_layers_step_on_the_same_clock_edges` runs one signal through each layer alone, degraded alike, and gets bit-identical outputs.
- Envelope position, settled as the notes proposed: `Hold::tick_scaled` takes a full scale per layer and quantises `s · q(x / s)`. For *degrade, then envelope* (the default) `s` is the loudest sounding slot's envelope × layer level. *Envelope, then degrade* passes 1, today's fixed step. On a decaying sine at 6 bits, the SNR 55 dB down is 37.3 dB against 0.0 dB (`tests/clock.rs`). At scale 1, or with the quantiser off, it's `tick` bit for bit.
- Budget: the kit's worst case is 2.1 µs a sample (10 % of an M3 core at 48 kHz). The degradation stage's share is about 0.27 µs, within 0004's 0.9 µs.
- The default (degrade, then envelope) changed the voices whose PCM layer is degraded by default: snare, rim, clap, crash, ride and tambourine. Goldens re-blessed.
