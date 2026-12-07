---
id: "0014"
title: "Degradation: the voice clock tracks tune; per-layer switches"
priority: high
created: 2026-12-07
epic: E003
depends: ["0013", "0011"]
---

## Summary

Each voice's stage wired in: its clock a base rate times the voice tune's ratio raised to the track amount, shared by its layers; per layer, on or off, bits, companding, the input filter and the envelope position (degrade then envelope, or envelope then degrade) (ADR 0001 §5).

## Acceptance criteria

- [ ] At 100% track, pitching a voice down an octave halves its clock (measured); at 0% the clock holds.
- [ ] A voice's degraded layers step on the same clock edges (a test).
- [ ] The two envelope positions measurably differ in the tail's noise.
- [ ] A kit with every stage on stays within 0004's budget.
