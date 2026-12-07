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

- [ ] Each kernel measured where it matters: the filters' responses,
      the half-band's stopband and passband ripple, the residuals'
      aliasing.
- [ ] No allocation in `process`; a test.
- [ ] Documented, `cargo doc` clean.
