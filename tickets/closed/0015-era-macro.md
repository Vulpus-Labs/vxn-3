---
id: "0015"
title: "The Era macro"
priority: high
created: 2026-12-07
epic: E003
depends: ["0014"]
---

## Summary

One macro moving clock rate, bit depth and filter order together from clean to early digital, offsetting the individual parameters (ADR 0001 §5). The path between is set by ear with the user.

## Acceptance criteria

- [x] Era at 0 is the parameters as set; at 1, the agreed early-digital settings.
- [ ] (moved to 0028) The user has set the path by ear.

## Close-out (2026-12-07)

- Era (global, 0–1) offsets every voice's DAC from the settings as set. Its clock goes down by up to two octaves. Each degraded layer's bits go down by up to six (Off counts as 17). The reconstruction becomes one 2-pole step gentler from 0.5, never below 2 poles, and an absent filter stays absent. Layers with Degrade off are untouched.
- At 0 it's the parameters as set: the goldens didn't change. At 1 it's the first path above. `tests/clock.rs`, on a 50 Hz sine at Clock 16 kHz and 12 bits: the hold's image follows the clock to 8 and 4 kHz at Era 0.5 and 1, and the quantising SNR falls 74.2 → 55.1 → 36.2 dB, about 6 dB a bit. `era_offsets_the_settings_as_set` checks the mapping's edges.
- The path by ear, and whether Era should also reach layers with Degrade off, are the kit review's (0028).
