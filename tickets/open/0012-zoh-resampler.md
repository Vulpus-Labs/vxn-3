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

- [ ] Aliasing within 3 dB of 0004's figures.
- [ ] Clock changes mid-note are smooth (no clicks; a test).
- [ ] Bypassed, the stage is bit-transparent.
