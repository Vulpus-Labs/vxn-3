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

## Notes

Since 0012 a voice's slots share its DAC: the slots' layers are summed
layer by layer before the hold, as one machine voice would play two
overlapping hits. "Degrade, then envelope" can't then put each slot's
envelope after the DAC. The hold is linear, so only the quantiser
cares: quantising `x · env` with a step scaled by `env` is `env · q(x)`,
noise that dies with the hit. With two slots sounding, the step could
follow the louder slot's envelope (the noise follows the dominant hit).
Settle it here; the alternative, a DAC per slot, doubles the stage's
worst case.

## Acceptance criteria

- [ ] At 100% track, pitching a voice down an octave halves its clock (measured); at 0% the clock holds.
- [ ] A voice's degraded layers step on the same clock edges (a test).
- [ ] The two envelope positions measurably differ in the tail's noise.
- [ ] A kit with every stage on stays within 0004's budget.
