---
id: "0019"
title: "Reverb return: filters, width, degradation"
priority: medium
created: 2026-12-07
epic: E004
depends: ["0017", "0014"]
---

## Summary

High-pass, low-pass and width on the return, and a degradation stage defaulting to 12-bit and reduced bandwidth (ADR 0001 §6).

## Acceptance criteria

- [x] Each control measured.
- [x] The return's degradation uses 0012-0013's stage, not a copy.

## Close-out (2026-12-07)

- `ret.rs`: the program's stereo output through the return's DAC, 2-pole Butterworth high-pass and low-pass, then width (side × Return Width), before the compressor and gate. Defaults: Degrade on, 12 bits, 24 kHz clock, HP 100 Hz, LP 9 kHz, width 1.
- The DAC is 0012–0013's stage: `vxn3-dsp`'s `Hold<2>`, `Quantiser`, `OnePole`, `Reconstruction`, and the mapping (Bits/Law → quantiser, the input filter's cutoff, the reconstruction's tracking) moved from `voice.rs` into a shared `dac` module both use. The dry goldens are bit-identical after the move.
- Each control measured (`ret::tests`): HP −3.01 dB at 100 and 500 Hz, −12.3 dB an octave below, flat three above; LP −3.01 dB at 2 and 9 kHz, −12.6 / −22.3 dB an octave above; width's side/mid ratio −∞, −6.02, 0.00, +6.02 dB at 0, 0.5, 1, 2; Bits: SNR 45.8 dB at 8 bits, 70.1 at 12 (6 dB a bit); Clock: a 5 kHz sine's image at 19 kHz (24 kHz clock) −58.7 dB, at 7 kHz (12 kHz clock) −18.3 dB; Degrade off: the input through, 9 samples late.
- In context, the default snare's return: −31.0 dBFS against −30.5 clean. The four wet goldens re-blessed (the return's defaults change them); the dry ones didn't move. The mode-switch click test now runs with the return clean, since its low-pass would hide a click made before it. Cost: within the measurement's noise (the plate still about 0.06 µs over idle).
