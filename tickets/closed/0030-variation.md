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

- [x] Variation declared at the end of the voice list, default 0 for every voice (ledger blessed, `PARAMETERS.md` reviewed).
- [x] Per-voice PRNG reset at transport start, or at activation without a transport; no allocation or lock on the audio thread.
- [x] At 0, sixteen hits at one velocity render bit-identical, all layers.
- [x] Above 0, hits differ, and two renders from transport start are bit-exact (a test).
- [ ] (moved to 0028) Jitter ranges at 100 % chosen by ear and recorded in ADR 0001 §8 (a starting point: ±15 cents tune, ±5 % decay, ±2 % clock).
- [ ] (moved to 0028) Per-voice defaults for hats, ride and tambourine settled at the kit review (0028).

## Close-out (2026-12-07)

- `variation` is the last voice parameter (ids 1063…2363), default 0; the ledger is blessed and `PARAMETERS.md` regenerated. 729 parameters in all.
- Each voice has a xorshift PRNG seeded from its position. `Drums::transport` reseeds every voice on the stopped → playing edge; a new engine starts seeded (activation).
- At Variation above 0 a hit draws cents, decay and clock jitter (±15 cents, ±5 %, ±2 % at 100 %) and its noise seed from the PRNG. At 0 all scales are 1 and the noise seed is the voice's fixed seed. The metal bank is shared per voice, so its pitch is not jittered; at 0 its phases reset when the voice goes idle.
- `tests/variation.rs`: sixteen hits at 0 bit-identical for every voice with every layer degraded; hits above 0 differ; two renders from transport start are bit-exact.
- Left open: the ranges by ear and the per-voice defaults, both at the kit review (0028). The noise layer (0008) and PCM round-robin (0010) consume the seed and PRNG.
