---
id: "0018"
title: "Plate mode into the gate"
priority: medium
created: 2026-12-07
epic: E004
depends: ["0016"]
---

## Summary

A plate reverb of vxn-3's own (a Dattorro-style tank, written fresh, its kernels in `vxn3-dsp`) as the second mode, gated by the same key (ADR 0001 §6).

## Acceptance criteria

- [x] Mode switch without clicks.
- [x] The gate shapes the reverb's tail as in the non-linear mode.

## Close-out (2026-12-07)

- `vxn3-dsp` gains `Delay`, `Allpass` (with reads inside and a modulated, fractional delay) and `Plate`, a Dattorro figure-eight tank written fresh from the paper. The non-linear program's diffusers now use the shared `Allpass` (goldens unchanged). Reverb Density sets the plate's decay, 0.5–0.9.
- Plate impulse (`plate::tests`): 3.4 / 1.4 / 0.8 dB per 100 ms at decay 0.5 / 0.78 / 0.9; sides' correlation 0.01; `clear` returns it to new, bit for bit.
- Mode switch without clicks (`tests/plate.rs`): with the gate closed the next hit plays the new mode exactly; open, a 20 ms crossfade, the outgoing program cleared after. The largest sample-to-sample step around the switch against elsewhere in the return: 0.0223 / 0.0245 non-linear → plate, 0.0382 / 0.0420 plate → non-linear, 0.0255 / 0.0308 there and back 5 ms apart.
- The gate shapes the plate as the non-linear program: the same opening and closing samples (44 and on), exact silence outside, the return held at about −29 dBFS against −30 on the default snare.
- Deterministic: golden `snare_plate`. Cost about 0.06 µs a sample over the reverb idle (`tests/cost.rs`).
