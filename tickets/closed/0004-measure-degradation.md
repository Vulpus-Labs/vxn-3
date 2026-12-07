---
id: "0004"
title: "Measure the degradation stage before building it"
priority: high
created: 2026-12-07
epic: E001
depends: ["0001"]
---

## Summary

A scratch harness (not shipped): a zero-order hold at fractional clock rates with BLEP residuals at each step, against a naive hold, on sines and on a synthesised snare. Measure aliasing below 20 kHz against the wanted images, and the cost per stage per sample on the M3. Decide the BLEP kernel (polyBLEP, or a longer minBLEP table) and the budget for a kit: fourteen voice clocks and the return's, and up to 42 quantisers and filters.

## Notes

`vxn3_dsp::blep` (two-sample polynomial) came with 0029, with its
figures on a sawtooth: the baseline to measure a longer kernel against.

## Acceptance criteria

- [x] Aliasing figures for naive and BLEP-corrected holds at clocks 4–48 kHz, host 48 and 96 kHz.
- [x] Cost per resampler and per quantiser and filter, per sample, and for a full kit, in µs.
- [x] ADR 0001 §5 updated with the kernel chosen and the figures.

## Close-out (2026-12-07)

The harness is `scratch/degradation` (a workspace member, not shipped);
its output is in `RESULTS.md` there. It compares a naive hold, the
two-sample polyBLEP and windowed-sinc tables of 8, 16 and 32 taps on
sines (exact and Hermite-read) and a synthesised snare, at hosts 48 and
96 kHz, and times each stage on the M3.

Two measuring faults found on the way, both fixed:

- Clocks that divide the host rate exactly (4, 8, 16 kHz at 48 kHz)
  put every step on a sample, so every kernel scored the floor. The
  clocks are now 4.1, 7.9 and 16.3 kHz.
- The tables stored the residual, which jumps by 1 at the step; a step
  landing a rounding error after a sample was read across the jump,
  giving a −64 dB comb at every table length (11.025 and 22.05 kHz,
  whose steps recur on whole samples). The tables now hold the smooth
  integrated step and subtract the unit step exactly.

Chosen, with the figures: a 16-tap table below 88.2 kHz, 8 taps above
(ADR 0001 §5). polyBLEP leaves −28 to −44 dB of aliasing on a 5 kHz
tone at low clocks; the 16-tap table is at or below −67 dB everywhere
(mostly at the floor) for 2.5× polyBLEP's cost. The kit's worst case is
under 0.9 µs a sample at 48 kHz, about 4.5 % of an M3 core.
