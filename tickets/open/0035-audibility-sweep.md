---
id: "0035"
title: "The audibility sweep"
priority: high
created: 2026-12-08
epic: E008
depends: []
---

## Summary

Which controls are heard (ADR 0002 §5). A scratch harness
(`scratch/audibility`) renders each voice with each parameter at its
extremes against its default and scores the change, so the exposed set
is chosen by measurement, not by guess.

## Method

- Each voice alone, a hit at velocity 1 (and 0.5 for velocity-shaped
  controls), the first 500 ms at 48 kHz, bus and reverb out.
- Both channels scored, the worse kept (so Pan is heard).
- The score: the largest difference, over 20 ms frames, of the
  third-octave band levels (dB, bands under −60 dB of the frame's peak
  floored), each band weighted by how loud it is; with the level change
  itself, as a level control's is plain.
- Each parameter at its minimum and maximum (a stepped one at every
  position) against the voice's default; then against the DAC on, for
  the DAC's controls, since they act only through it.

## Acceptance criteria

- [x] The harness, with its `RESULTS.md`: every parameter's score on
      every voice.
- [ ] A threshold, checked by ear on a handful of scores near it.
- [x] The exposed set proposed in ADR 0002 §5 from the figures.
- [ ] The user has confirmed the set.
