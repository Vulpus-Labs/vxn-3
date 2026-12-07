---
id: "0030"
title: "Variation: per-hit round-robin, free-running noise, jitter"
priority: medium
created: 2026-12-07
epic: E006
depends: ["0003"]
---

## Summary

A per-voice Variation control, 0–100 %, from identical hits (electronic music) to a player's variation (sampled kits). At 0 every hit at a given velocity is bit-identical. Above 0 the noise layer runs on across hits (0008), the PCM layer steps through its variants (0010), and each hit takes a small random offset to tune, decay and the degradation clock, scaled by the amount. Order and offsets come from a per-voice PRNG reset at transport start, or at activation without a transport (ADR 0001 §8).

This ticket owns the parameter, the PRNG and the jitter; 0008 and 0010 consume them.

## Acceptance criteria

- [ ] Variation declared at the end of the voice list, default 0 for every voice (ledger blessed, `PARAMETERS.md` reviewed).
- [ ] Per-voice PRNG reset at transport start, or at activation without a transport; no allocation or lock on the audio thread.
- [ ] At 0, sixteen hits at one velocity render bit-identical, all layers.
- [ ] Above 0, hits differ, and two renders from transport start are bit-exact (a test).
- [ ] Jitter ranges at 100 % chosen by ear and recorded in ADR 0001 §8 (a starting point: ±15 cents tune, ±5 % decay, ±2 % clock).
- [ ] Per-voice defaults for hats, ride and tambourine settled at the kit review (0028).
