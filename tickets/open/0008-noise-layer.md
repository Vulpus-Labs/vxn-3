---
id: "0008"
title: "Noise layer and snappy"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003"]
---

## Summary

White noise (xorshift, per-voice seed) through a TPT band-pass or high-pass, with its own envelope. Snappy sets the layer's level and decay against the body (ADR 0001 §3).

## Acceptance criteria

- [ ] Filter mode, cutoff, resonance, level, decay and snappy work.
- [ ] Noise is deterministic per voice seed: a bit-exact render test.
