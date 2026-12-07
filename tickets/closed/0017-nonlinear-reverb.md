---
id: "0017"
title: "Non-linear reverb program"
priority: medium
created: 2026-12-07
epic: E004
depends: ["0016"]
---

## Summary

A dense multi-tap diffusion network with a flat or rising amplitude envelope over the hold, deterministic, the default mode (ADR 0001 §6).

## Acceptance criteria

- [x] Flat and rising envelopes measured over the hold.
- [x] Deterministic: a bit-exact render test.
- [x] Cost recorded.

## Close-out (2026-12-07)

- `nonlinear.rs`: four series all-passes (1.3, 2.9, 4.7, 7.1 ms; gain 0.45–0.7 with Density) into one delay line (2.5 s, a power of two), read by 12–64 taps (Density), one jittered within each cell of a grid over the hold and release, from a fixed seed. Even taps left, odd right; each side's gains square-sum to 1. Flat, or Rising from −20 dB. No feedback. Replaces 0016's placeholder.
- Taps are laid when the gate opens from closed (that hit's hold plus the release) and kept while open; the line is cleared when it closes. The pre-gate compressor is now linked across the sides.
- Envelopes, an impulse over 280 ms in eight windows (`nonlinear::tests`): Flat at Density 0.7 −2.4, then within 0.2 dB; at 1 −2.5, then within 0.5 dB; at 0 within 4.7 dB. Rising at 0.7: −18.2 −12.3 −8.4 −6.1 −4.0 −2.5 −1.3 0.0. Energy returned within 10⁻⁶ at Density 0 and 1. On the default snare the return holds about −30 dBFS within 1 dB with Flat; Rising climbs 16.7 dB.
- Deterministic: `it_is_deterministic` (both sides, bit for bit) and goldens `snare_flat`, `snare_rising`, `clap_flat` (debug and release agree). The dry goldens didn't change.
- Cost (`tests/cost.rs`, now with every voice sending and the gate held open at Density 1): about 0.1 µs a sample over the reverb idle, 0.5 % of an M3 core; the kit 2.1 µs. Clearing the line: 6.5 µs at 48 kHz, 11.9 µs at 96 kHz, once per close.
- Reverb Mode's Plate still plays the non-linear program until 0018.
