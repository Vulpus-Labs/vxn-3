---
id: "0056"
title: "An early-90s kit: 16-bit ROM"
priority: medium
created: 2026-12-08
epic: E008
depends: []
---

## Summary

A year for the 16-bit ROM drum machines and samplers of the late 80s
and early 90s (ADR 0002 §1): near-clean conversion, so the character is
the voicing (short, bright, compressed ROM hits) more than the DAC.

## Acceptance criteria

- [x] Candidate machines' rates and depths looked up and cited (the
      Alesis HR-16 and SR-16, Roland R-8, Akai MPC3000 among them); the
      year chosen from them.
- [x] Bits gains 16 and Clock a 44.1 kHz (or the machines') position if
      needed, appended in order; the DAC's cost re-measured at the new
      positions.
- [x] `YEARS` gains the year; voiced in `def::KITS`; scored apart from
      1987 and 1988; Balance's table re-blessed.
- [x] ADR 0002 §1 updated; ~~the user has played it~~: moved to 0040.

## Close-out (2026-12-08)

- Sources: the Roland R-8 (1989), 16-bit at 44.1 kHz (Roland's
  technical specifications); the Akai MPC3000 (1993 or 1994), 16-bit
  linear at 44.1 kHz (its service manual); the Alesis SR-16 (1990),
  16-bit samples, an 18-bit DAC, no rate found; the HR-16 (1987), 16-bit
  at 47 kHz by one retailer only. The year: **1990**.
- Clock gains 44.1 kHz, at the end (no position moved); ADR 0001 §5
  cites it. Bits gains no 16: measured as not needed (ADR 0002 §1,
  `audibility -- clean`, `scratch/audibility/CLEAN.md`), so 12 stands
  for it.
- `YEARS` gains 1990 at the end; no kit moved. Voiced in `def::KITS`;
  Balance's table grew a column, the others unchanged. Scored at least
  2.8 dB from 1988 and 5.5 from 1987 on every voice.
- The kit list snapshot re-blessed (a seventh row).
- Heard by the user: with 0040.
