---
id: "0022"
title: "Accent from velocity; gate hold modulated"
priority: medium
created: 2026-12-07
epic: E006
depends: ["0011", "0016"]
---

## Summary

Velocity sets an accent amount moving level, snap (noise level and transient) and drive together, scaled by each voice's accent depth; gate hold takes accent as a source (ADR 0001 §8).

## Acceptance criteria

- [x] An accented hit is louder, snappier and more driven than an unaccented one at the same settings (measured).
- [x] Accented snares hold the gate longer by the set amount.
- [x] Accent is independent of Velocity → PCM (0010): with Velocity → PCM at 0, accent still scales level, snap and drive, and the PCM layer's velocity layer does not change.

## Close-out (2026-12-07)

- Full velocity plays as set; below it a hit has softness `s = Accent × (1 − velocity)`. Its layers drop 18·s dB at the strike, the noise 12·s dB more (snap); the voice's chain takes Drive × (1 − s) and Transient − s from the latest hit. Velocity 1 is bit-for-bit the old sound: goldens unchanged.
- `tests/accent.rs`, the snare at depth 1, velocity 0.5 against 1: body −9.00 dB and noise −15.00 dB after the attack; at Transient 1 the attack's peak over the body falls 32.8 → 27.2 dB; the low tom's drive share at Drive 1 falls −3.9 → −8.1 dB. At depth 0 velocity changes nothing, bit for bit.
- Gate hold: Gate Hold × (1 − 0.5 × Accent to Hold × s). At Accent to Hold 1 and the snare's depth 0.5, velocity 1, 0.5 and 0 hold 250, 218.75 and 187.5 ms, within a sample; at 0, 250 at any velocity.
- With Velocity → PCM at 0, the PCM layer alone at velocity 0.5 is the full-velocity one × −9 dB to −134 dB after the attack: same velocity layer, scaled. The PCM tests set Accent 0 so velocity reaches them only through Velocity → PCM.
- Accent's spans and the kit's depths by ear are the kit review's (0028). Cost unchanged: 2.2 µs a sample with every voice degraded.
