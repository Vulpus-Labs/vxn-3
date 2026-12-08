---
id: "0038"
title: "Macros"
priority: medium
created: 2026-12-08
epic: E008
depends: ["0037"]
---

## Summary

The macros (ADR 0002 §4): kit-wide (Age, Room, Punch, Tone, to be
confirmed by the user) and one or two per voice, the snare's Weight,
Crack and Size the model (0024). Each offsets the kit's values; at 0 the
kit plays as voiced.

## Acceptance criteria

- [ ] The user has chosen the macros; ADR 0002 §4 updated.
- [ ] On the faceplate: kit-wide ones in the header or column, a
      voice's in its voice panel (0041), under its chain.
- [ ] Each measured with 0035's score: every macro audible over its
      range on every kit.

## Progress (2026-12-08)

- Each voice's Character (ADR 0002 §4), parameter 77: Body/Noise,
  Body/PCM, Sweep, Snap or Band by voice. It began as Balance, body
  against noise, which did nothing on single-layer voices.
- Balance's ends are as loud as each other at every kit (the user,
  2026-12-08): a measured tilt per voice and kit, the first layer
  against the rest (ADR 0002 §4, `tests/balance.rs`).
