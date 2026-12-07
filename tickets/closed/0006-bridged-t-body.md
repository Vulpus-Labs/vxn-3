---
id: "0006"
title: "Bridged-T body for snare and toms"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003"]
---

## Summary

One or two impulse-excited modal resonators (complex one-poles), detuned by a ratio, with tune, decay and a pitch-envelope amount, 808/909-style (ADR 0001 §3): two for the snare and toms, one high and short for the rim, one very high for the claves.

## Acceptance criteria

- [x] Each resonator rings at its frequency with the decay set (measured, within 1%).
- [x] The pitch envelope bends them together without clicks.
- [x] Snare, rim, three toms and claves sound with their defaults; a bit-exact render test each.

## Close-out (2026-12-07)

`body::BridgedT`: two complex one-poles, each `z ← r·e^{jω}·z`, struck
with `z = 1` and read from the imaginary part, so a hit starts at 0. The
second rings at Body Detune × the first and is mixed at 0.7 (at Detune 1
the two are one, as the rim's and claves' defaults set). Both bend by
the pitch envelope and decay by Body Decay (to −60 dB). A steady pitch
reuses its rotation; a gliding one recomputes `sin_cos` per sample.
Own pitches (ADR 0001 §3): snare 180, toms 90/130/185 Hz, rim 1.7 kHz,
claves 2.5 kHz.

Measured (`tests/bridged_t.rs`): each of the six voices at Detune 1,
decay 300 ms, rings at its pitch to 0.01 Hz and decays in 300.0 ms. The
snare at Detune 1.6 has its second mode at 288 Hz, −3.1 dB; between the
two, −95 dB. A tom bent 18 st over 40 ms: largest sample step 0.0235,
under the bent wave's own 0.0367; it settles at 90 Hz.

`tests/golden.rs` now holds every sounding voice's bit-exact render
(kick, snare, rim, three toms, claves), ARM64 macOS only; the kick's
moved there from `kick.rs`. The goldens will change as the noise and
PCM layers arrive: re-bless them then, after listening.
