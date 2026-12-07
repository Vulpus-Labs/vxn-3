---
id: "0012"
title: "Degradation: zero-order hold with BLEP residuals"
priority: high
created: 2026-12-07
epic: E003
depends: ["0004"]
---

## Summary

The resampler from 0004's chosen design: a hold at a fractional clock, each step corrected by a BLEP residual at its position (ADR 0001 §5). A stage with a bypass, allocation-free: one clock and hold per voice (ADR 0001 §5), driving each degraded layer's samples.

## Notes

0004 chose the kernel (ADR 0001 §5): a 16-tap windowed-sinc table below
88.2 kHz hosts, 8 taps above, the smooth step tabulated and the unit
step subtracted exactly (interpolating the residual across its jump
made a −64 dB comb of spurs). Its latency, half the kernel, is reported
to the host, and bypassed paths are delayed to match: "bit-transparent"
below means the same samples, that many samples late. The harness's
`Zoh` (`scratch/degradation`) is the shape to start from.

## Acceptance criteria

- [x] Aliasing within 3 dB of 0004's figures.
- [x] Clock changes mid-note are smooth (no clicks; a test).
- [x] Bypassed, the stage is bit-transparent.

## Close-out (2026-12-07)

`vxn3_dsp::Hold<L>` is one clock holding `L` layers; `StepTable` is the
step, built once per sample rate (16 taps below 88.2 kHz, 8 above) and
shared. The table holds the smooth integrated step and subtracts the
unit step exactly. The hold reads its input at each clock instant by
cubic Hermite, a sample behind, and draws each step 8 samples late
whichever kernel: its latency is 9 samples at every rate, which
`vxn3_engine::LATENCY` gives and the plugin reports (silkscreen's
`LATENCY` is a constant). The clock is held at or below the host rate,
so a sample has at most one step.

Each voice now runs its slots' layers, summed layer by layer, through a
`Hold<3>` at its Clock, each layer bypassed when its Degrade is off.
After its last slot ends a voice runs 9 more samples to flush the hold,
then resets it. Clock tracking and the per-layer settings beyond the
switch are 0013 and 0014.

Tests (`crates/vxn3-dsp/tests/hold.rs`):

- Aliasing of a 5 kHz sine at 48 kHz, clocks 4.1–47.5 kHz: −48.4 to
  −49.7 dB, within 0.6 dB of 0004's Hermite-read figures. A 1 kHz sine:
  about −87 dB. At 96 kHz: −67.6 dB (5 kHz), −88.6 dB (1 kHz).
- A bypassed layer is its input 9 samples late, bit for bit; silence
  holds silence exactly.
- The clock jumping between 6 and 30 kHz every 1001 samples on a 200 Hz
  sine: worst error from the input 0.1993, against 0.1991 held steadily
  at 6 kHz. A clock change takes effect at the next step, so it can't
  click.
- The allocation test covers the hold, retuned every sample.
