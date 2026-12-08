---
id: "0054"
title: "Six bits"
priority: medium
created: 2026-12-08
epic: E008
depends: []
---

## Summary

A 6-bit position on the DAC's Bits (ADR 0001 §5): the TR-707's crash
and ride and the TR-909's hats and cymbals were 6-bit, and 1983 (0055)
needs it. Bits becomes 12, 8, 6, 4.

## Acceptance criteria

- [x] `BITS`/`DAC_BITS` gain 6, in order; every kit's and the return's
      Bits value checked against the new positions (4 moves from 2 to
      3); no build is public, so positions may move.
- [x] Measured with 0035's score: 6 bits audibly apart from 8 and 4 on
      the cymbals through the DAC; figures in ADR 0001 §5. Apart from 8
      only with the envelope first (see close-out).
- [x] ADR 0001 §5 updated; snapshots re-blessed if the faceplate's Bits
      legend changes (it has none: Bits is a kit's control).

## Close-out (2026-12-08)

- `def::BITS` and `DAC_BITS` are 12, 8, 6, 4; Bits and Return Bits
  both. No kit and no default used 4 bits, so no kit value moved; the
  tests that set 4 bits by position (`voice.rs`, `clock.rs`) moved to
  position 3. `PARAMETERS.md` re-blessed; no id changed.
- On a steady sine, linear: 8 bits 49.5 dB, 6 bits 36.6, 4 bits 22.9
  (`tests/clock.rs`, which now holds 6 bits 12 dB from each).
- Heard (`scratch/audibility -- bits`, `scratch/audibility/BITS.md`):
  with the quantiser following the envelope (the default), 8 → 6
  scores under 1 dB on every voice, µ-law or linear, as 12 → 8 does.
  With the envelope first and linear steps, the tail crumbles and
  8 → 6 is heard on the hats, ride, snare and kick (4.9–56.5 dB), not
  the crash (0.6). 6 → 4 is heard in both. So 6 bits is a machine's
  sound only with *envelope, then degrade* and linear steps, which is
  how 0055 voices its cymbals; ADR 0001 §5.
