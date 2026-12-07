---
id: "0007"
title: "Metal body: hats, cymbals, cowbell"
priority: high
created: 2026-12-07
epic: E002
depends: ["0003"]
---

## Summary

Square oscillators at fixed ratios, BLEP band-limited, summed into a band-pass (ADR 0001 §3): the 808's six inharmonic squares for the hats (the user's choice), the crash and the ride, each with its own decay and band; the 808's two squares (about 540 and 800 Hz) for the cowbell.

## Acceptance criteria

- [x] Closed hat, open hat, crash, ride and cowbell sound with their defaults.
- [x] Aliasing below −80 dB at the default tunes (measured).
- [x] A bit-exact render test each.

## Close-out (2026-12-07)

`vxn3_dsp::SquareBank`: up to six squares summed, each edge drawn with
`StepTable`'s windowed-sinc step (0004's 16-tap kernel, 8 at 88.2 kHz
and up), 8 samples late. The two-sample polyBLEP leaves −30 to −40 dB on
a square, nowhere near the −80 asked; the table costs little here, at
about 0.11 edges a sample across the six.

The engine's metal voices each hold one bank and a TPT band-pass,
shared by their hits (as the 808's six squares were), each hit an
envelope over it. Tune moves the squares and band together. Banks and
bands are in `body::metal` and ADR 0001 §3; levels are set so each voice
peaks at 0.65–0.75 at Body Level 0 dB. The bands and levels are first
picks for 0028's listening review.

Measured:

- Aliasing below 20 kHz of each square (`vxn3-dsp/tests/squares.rs`,
  Kaiser window), 48 kHz: 205.3 Hz −91.6, 304.4 −91.9, 369.6 −93.2,
  522.7 −96.4, 540 −93.2, 799.1 −109.1 dB (800 Hz divides 48 kHz, hiding
  its aliases: −141.8). At 96 kHz, −105.7 to −152.2 dB.
- Each metal voice (`tests/metal.rs`) at decay 400 ms: decays in 385–402
  ms; spectral centroid near its band (hats 7.6 kHz, crash 4.9, ride
  3.6, cowbell 1.1).
- The cowbell an octave up: its 800 Hz square moves to 1600 Hz at the
  same level; nothing left at 800 (−162 dB).
- Golden renders for the five (`tests/golden.rs`).

Choke groups (the open hat cut by the closed) are 0023.
