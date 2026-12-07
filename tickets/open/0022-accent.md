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

- [ ] An accented hit is louder, snappier and more driven than an unaccented one at the same settings (measured).
- [ ] Accented snares hold the gate longer by the set amount.
- [ ] Accent is independent of Velocity → PCM (0010): with Velocity → PCM at 0, accent still scales level, snap and drive, and the PCM layer's velocity layer does not change.
