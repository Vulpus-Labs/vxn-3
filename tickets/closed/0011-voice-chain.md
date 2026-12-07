---
id: "0011"
title: "The voice chain: drive, tilt, transient"
priority: high
created: 2026-12-07
epic: E002
depends: ["0005", "0006", "0007", "0008", "0009", "0010", "0029"]
---

## Summary

Layers summed, then drive (soft saturation, 2× oversampled with `vxn3-dsp`'s half-band), tilt EQ about a pivot, and the transient shaper (fast minus slow follower), then pan, level and the send (ADR 0001 §4).

## Acceptance criteria

- [x] Each stage's response measured (drive's harmonics, tilt's slope, the transient's attack gain).
- [x] All fourteen voices sound through the chain to the main output.
- [x] A kit's CPU at 48 kHz, fourteen voices playing, recorded.

## Close-out (2026-12-07)

- `crates/vxn3-engine/src/chain.rs`: drive (tanh at 2×, half-band always running), tilt (a first-order shelf pair, unity at 1 kHz) and transient (envelope against a slow copy, 10 % dead zone), after each voice's DAC and before its level and pan. The engine's latency is now 44 samples (9 + the half-band's 35). ADR 0001 §4 and §5 record it.
- Measured (`chain.rs` tests):
  - Drive's harmonics: H3 −21.0 / −10.0 dB at 0.5 / 1; even harmonics below −130 dB.
  - Drive's aliasing on a −6 dB 7 kHz sine: −71.7 dB at 0.5, −26.8 dB at 1. Offline, ADAA would buy about 13 dB at full drive; it's left for the kit review (0028).
  - Tilt at ±12 dB: ∓5.96 dB at 50 Hz, ±5.98 dB at 16 kHz, 0.0 dB at the pivot.
  - Transient's attack gain at +1, +0.5 and −1: +10.9, +5.5 and −10.8 dB; a held tone 0.00 dB.
  - At 0 the chain is exactly the half-band round trip.
- All fourteen voices sound through the chain to the main output; the goldens are re-blessed (latency and half-band).
- The kit's CPU: about 2.0 µs a sample, 9.5 % of one M3 core at 48 kHz. That's the worst case: every voice struck twice a second, every layer on and degraded, the chain busy (`tests/cost.rs`, ignored by default; run in release).
- Found on the way:
  - The PCM resampler spent about 30 ns a read on its weights. Reads at rates up to 5/3 now come from a polyphase table (12 ns). That's allowed because the ROM is band-limited to 18 kHz; worst aliasing is now −93.6 dB.
  - A body whose level is off at the strike now stays silent for the hit, as the noise and PCM layers already did, rather than holding the slot open.
