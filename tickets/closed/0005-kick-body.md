---
id: "0005"
title: "Kick body: swept sine or triangle"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003"]
---

## Summary

The kick's body: a sine or triangle (the triangle band-limited with BLAMP residuals) whose pitch falls exponentially from tune × 2^(pitch-env amount) to tune; its own decay envelope; a click from the noise layer (ADR 0001 §3).

## Acceptance criteria

- [x] Tune, decay, pitch-env amount and time, and the waveform choice work and are smoothed.
- [x] Triangle aliasing below −90 dB at the kick's range (measured).
- [x] A bit-exact render test.

## Close-out (2026-12-07)

The kick's body sounds. `vxn3_dsp::Triangle` is a triangle with BLAMP
corners, one sample late; the engine's `body::Kick` reads a sine from
the same phase (so the two align) and crossfades them by Body Wave. Its
pitch is 50 Hz × 2^((Tune + Body Tune) / 12), the pitch envelope's
semitone offset decaying with Body Pitch Time as time constant; Body
Decay is the time to −60 dB, and the body ends at −100 dB. ADR 0001 §3
records these definitions. The click is the noise layer's (0008).

Each slot now holds its hit's body; a slot ends when its body has
decayed and its stub layers' time is up. Tune, Body Tune, pitch-env
depth, wave and level glide per sample; decay and pitch-env time per
block. A voice struck from rest snaps its glides first, so a change made
while it was quiet doesn't glide into the hit (found by the tests: a
kick played straight after its bend was set started from the old one).

Measured (`crates/vxn3-engine/tests/kick.rs`,
`crates/vxn3-dsp/tests/triangle.rs`):

- Settles at 50.00 Hz; the first cycles at about 140 Hz (24 st, 30 ms).
  Tune +12, Body Tune −5: 50 × 2^(7/12) within 0.2 Hz.
- At Body Decay 200 ms, −60.0 dB 200 ms later.
- Third harmonic: triangle −19.1 dB (1/9, as it should be), sine
  −124.5 dB.
- Triangle aliasing below 20 kHz at 48 kHz, BLAMP against naive (Kaiser
  window, below Blackman-Harris's −92 dB floor): 31.3 Hz −113.0 (naive
  −96.4), 52.7 Hz −106.3 (−89.6), 83.1 Hz −100.1 (−83.7), 121.9 Hz −95.3
  (−78.7) dB; up the pitch envelope, 243.7 Hz −85.9 and 487.3 Hz
  −77.7 dB.
- Tune jumping an octave and the wave switching mid-hit: the largest
  sample-to-sample step 0.0050, under a 100 Hz wave's own 0.0157.
- A default kick renders bit-exactly against `tests/golden/kick.f32`
  (`VXN3_BLESS=1` rewrites it). The engine uses the platform's `sin`
  and `exp2`, so the golden file is ARM64 macOS's; elsewhere the test is
  ignored.
