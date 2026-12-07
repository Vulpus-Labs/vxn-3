---
id: "0029"
title: "vxn3-dsp: the kernels the engine builds on"
priority: high
created: 2026-12-07
epic: E001
depends: ["0001"]
---

## Summary

vxn-3 depends on nothing private (ADR 0001 §1), so it writes its own
generic kernels, fresh, each with its tests: parameter smoothing, a
one-pole and a TPT state-variable filter, xorshift noise, a 2× half-band
oversampler, and BLEP and BLAMP residuals (the kernel 0004 chooses).
The compressor and the plate's blocks come with 0020 and 0018.

## Notes

Parameter smoothing (`Smoothed`, a one-pole that lands exactly on its
target) came with 0003.

## Acceptance criteria

- [x] Each kernel measured where it matters: the filters' responses,
      the half-band's stopband and passband ripple, the residuals'
      aliasing.
- [x] No allocation in `process`; a test.
- [x] Documented, `cargo doc` clean.

## Close-out (2026-12-07)

`vxn3-dsp` holds `Smoothed` (0003), `OnePole` and `Svf` (TPT forms),
`Noise` (xorshift32), `HalfBand` with `HalfBandUp` and `HalfBandDown`,
and `blep` and `blamp`. Each has its measurement in `tests/`
(`cargo test -p vxn3-dsp --release -- --nocapture` prints the figures).

- **Filters:** the one-pole and the SVF (low, band, high; Q 0.707 and 4)
  match their analogue prototypes through the bilinear warping to within
  0.05 dB from 100 Hz to 15 kHz; the one-pole's −3 dB point is exact. The
  SVF swept 200 Hz–15.2 kHz at 30 Hz, Q 8, stays bounded.
- **Noise:** mean and variance of the uniform distribution; the spectrum's
  halves within 0.03 dB.
- **Half-band:** 71 taps (18 nonzero pairs), Kaiser β 8.96. At 48 kHz:
  passband ripple ±0.0003 dB to 20 kHz, stopband −89.7 dB from 28 kHz; a
  10 kHz tone's image after upsampling −111 dB. Up then down returns the
  signal 35 samples late, worst error 6e-6.
- **Residuals:** two-sample polynomial BLEP and BLAMP. Aliasing below
  20 kHz against the fundamental, at 48 kHz:

  | | 440 Hz | 1234.567 Hz | 4321 Hz |
  |---|---:|---:|---:|
  | saw, naive | −18.5 dB | −13.9 dB | −8.6 dB |
  | saw, BLEP | −38.6 dB | −33.9 dB | −29.0 dB |
  | triangle, naive | −62.0 dB | −48.2 dB | −31.4 dB |
  | triangle, BLAMP | −78.3 dB | −63.8 dB | −46.8 dB |

  0004 had not run, so these are the two-sample kernels, and they are
  0004's baseline: if it chooses a longer kernel for the degradation
  stage, it goes here beside them.
- An allocation-counting test runs every kernel's per-sample work.
