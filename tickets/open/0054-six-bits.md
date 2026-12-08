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

- [ ] `BITS`/`DAC_BITS` gain 6, in order; every kit's and the return's
      Bits value checked against the new positions (4 moves from 2 to
      3); no build is public, so positions may move.
- [ ] Measured with 0035's score: 6 bits audibly apart from 8 and 4 on
      the cymbals through the DAC; figures in ADR 0001 §5.
- [ ] ADR 0001 §5 updated; snapshots re-blessed if the faceplate's Bits
      legend changes.
