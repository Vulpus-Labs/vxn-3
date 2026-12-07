---
id: "0005"
title: "Kick body: swept sine or triangle"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003"]
---

## Summary

The kick's body: a sine or triangle (the triangle band-limited with BLAMP residuals) whose pitch falls exponentially from tune × 2^(pitch-env amount) to tune; its own decay envelope; a click from the noise layer (ADR 0001 §3).

## Acceptance criteria

- [ ] Tune, decay, pitch-env amount and time, and the waveform choice work and are smoothed.
- [ ] Triangle aliasing below −90 dB at the kick's range (measured).
- [ ] A bit-exact render test.
