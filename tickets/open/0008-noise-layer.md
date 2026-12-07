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

- [ ] Filter mode, cutoff, resonance, level, decay and snappy work.
- [ ] Noise is deterministic per voice seed: a bit-exact render test.
- [ ] With Variation (0030) at 0 the noise restarts from its seed on each hit: two hits render bit-identical. Above 0 it runs on across hits, and a render from transport start is still bit-exact.
