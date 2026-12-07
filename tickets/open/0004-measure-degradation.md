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

- [ ] Aliasing figures for naive and BLEP-corrected holds at clocks 4–48 kHz, host 48 and 96 kHz.
- [ ] Cost per resampler and per quantiser and filter, per sample, and for a full kit, in µs.
- [ ] ADR 0001 §5 updated with the kernel chosen and the figures.
