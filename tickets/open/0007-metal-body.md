---
id: "0007"
title: "Metal body: hats, cymbals, cowbell"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003"]
---

## Summary

Square oscillators at fixed ratios, BLEP band-limited, summed into a band-pass (ADR 0001 §3): the 808's six inharmonic squares for the hats (the user's choice), the crash and the ride, each with its own decay and band; the 808's two squares (about 540 and 800 Hz) for the cowbell.

## Acceptance criteria

- [ ] Closed hat, open hat, crash, ride and cowbell sound with their defaults.
- [ ] Aliasing below −80 dB at the default tunes (measured).
- [ ] A bit-exact render test each.
