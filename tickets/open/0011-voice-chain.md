---
id: "0011"
title: "The voice chain: drive, tilt, transient"
priority: high
created: 2026-12-07
epic: E002
depends: ["0005", "0006", "0007", "0008", "0009", "0010", "0029"]
---

## Summary

Layers summed, then drive (soft saturation, 2× oversampled with `vxn3-dsp`'s half-band), tilt EQ about a pivot, and the transient shaper (fast minus slow follower), then pan, level and the send (ADR 0001 §4).

## Acceptance criteria

- [ ] Each stage's response measured (drive's harmonics, tilt's slope, the transient's attack gain).
- [ ] All fourteen voices sound through the chain to the main output.
- [ ] A kit's CPU at 48 kHz, fourteen voices playing, recorded.
