---
id: "0013"
title: "Degradation: input filter, quantiser, reconstruction"
priority: high
created: 2026-12-07
epic: E003
depends: ["0012"]
---

## Summary

The input filter (weak, optional), the quantiser (4–16 bits, linear or µ-law companded) and the reconstruction filter (none, 2, 4 or 6 poles; cutoff fixed or tracking the clock) (ADR 0001 §5).

## Acceptance criteria

- [x] µ-law's noise follows the signal's level (measured against linear at the same bits).
- [x] The reconstruction filter's cutoff tracks the clock when set to, and holds when fixed.
- [x] Each step bypassable, bit-transparent when bypassed.

## Close-out (2026-12-07)

`vxn3-dsp` gains `Quantiser` (linear or µ-law, mid-tread, `OFF`) and
`Reconstruction` (Butterworth, 0/2/4/6 poles, cascaded TPT sections).
The hold applies each layer's quantiser to the new sample at each clock
tick. Each voice now runs, per layer, its input filter (a one-pole,
`0.5 · clock · 4^(1 − amount)`, off at 0), the hold and quantiser, and
then the sum of its degraded layers through its reconstruction filter
(tracking: 0.45 × clock). ADR 0001 §5 records the mappings. The Bits
parameters gain "Off" after "16" (ids unchanged), so the quantiser can
be bypassed like the other steps.

Measured:

- 8 bits, a 997 Hz sine from −1 to −36 dB: signal-to-noise 49.1 → 14.8 dB
  linear, 38.3 → 35.9 dB µ-law. At full scale linear is finer, below
  about −12 dB µ-law.
- Reconstruction at 4 kHz, 2/4/6 poles: −3.010 dB at the cutoff, and an
  octave up −13.53, −26.68, −40.01 dB, matching Butterworth through the
  bilinear warping.
- Tracking: cutoff 5.4 kHz at a 12 kHz clock, 10.8 kHz at 24 kHz; fixed,
  it stays at its setting as the clock moves.
- Bypass: the quantiser off and the reconstruction off are bit-transparent;
  a voice whose layers have Degrade off passes them through bit for bit
  (9 samples late) with every other setting at its roughest; with
  Degrade on and every step off, a voice equals the hold alone, bit for
  bit.
