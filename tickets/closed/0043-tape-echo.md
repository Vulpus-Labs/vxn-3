---
id: "0043"
title: "A tape echo, a second send per voice"
priority: medium
created: 2026-12-08
epic: E005
depends: ["0041"]
---

## Summary

The user (2026-12-08): "I reckon we have space now for a second
per-channel send, to a tape-flavoured delay." ADR 0003.

## Acceptance criteria

- [x] A tape echo kernel in `vxn3-dsp`: Hermite read, gliding time,
      wow, flutter and drift, a saturating record head, feedback
      through a high-pass and a tone low-pass; tested.
- [x] Its aliasing and cost measured (`scratch/tape`), the figures and
      the choice of 4× in ADR 0003.
- [x] Echo Send per voice and the echo's globals, at the end of the
      table; the echo's return metered.
- [x] On the faceplate: ECHO on every strip, the echo's controls on a
      tab beside the reverb's.
- [x] Tests: a sent voice comes back after Echo Time, mono, and reset
      clears the tape; the tabs switch pages.

## Close-out (2026-12-08)

Built as ADR 0003 says. The plate's layout now draws any number of page
groups (`voice` and `fx`); the editor's shown pages list `fx` first.
The echo runs every block rather than sleeping: at 4× it costs about
0.4 % of a core at 48 kHz.

Later the same day: the echo and the gate got dotted divisions (one
shared list), and Echo Drive's output is made up outside the loop, so
drive is heard as saturation rather than as a drop in level (ADR 0003
§2, §4).
