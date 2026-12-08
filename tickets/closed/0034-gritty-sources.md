---
id: "0034"
title: "Sources that the real clocks can grind"
priority: high
created: 2026-12-08
epic: E007
depends: ["0033"]
---

## Summary

The Clock dial is near inaudible on most of the kit (the user,
2026-12-08: a snare's PCM alone sounds the same at every clock). The
clocks stay real machines' rates (25–40 kHz, 0033; the user,
2026-12-08). What changes is what's fed to them: a clock is only heard
where its source has energy above the clock's Nyquist (12.5 kHz at
25 kHz) to fold down, or where pitching puts images or folds in the band.

## Measured (2026-12-08)

Each voice, each layer alone through its DAC (12 bits, 6-pole
reconstruction, velocity 1, the first 8192 samples at 48 kHz). "Above
12.5k" is the layer's energy there against its whole; "fold" is the
difference between 25 kHz and 40 kHz clocks in 0–10 kHz, against the
layer's own 0–10 kHz energy: how much of the audible band the clock
changes.

| Voice | Layer | Above 12.5k | Fold, 25 vs 40 kHz |
|---|---|---:|---:|
| Kick | body / PCM | −68 / −69 dB | −36 / −36 dB |
| Snare | body / PCM | −73 / −40 dB | −25 / −13 dB |
| Rim | body / PCM | −56 / −66 dB | −9 / −7 dB |
| Clap | PCM | −20 dB | −3 dB |
| Toms | body / PCM | −68…−72 / −71 dB | −27…−32 / −31 dB |
| Closed, open hat | body / PCM | −19 / −31 dB | +1 / −11 dB |
| Crash | body / PCM | −24 / −24 dB | −2 / −8 dB |
| Ride | body / PCM | −32 / −59 dB | −3 / −2 dB |
| Cowbell | body / PCM | −57 / −31 dB | −16 / −11 dB |
| Claves | body / PCM | −66 / −31 dB | −5 / −11 dB |
| Tambourine | PCM | −13 dB | +2 dB |

The metal banks (hats, cymbals) already grind: their squares carry
harmonics to the host's Nyquist. The noise layers' figures are large
but meaningless: folded noise is noise (0033). The membranes (kick,
snare, toms), in body and PCM alike, have almost nothing above 12.5 kHz,
so no clock touches them. The ROM's partials stop at 15.5 kHz and its
band limit is 16 kHz (stopband 18 kHz), under the resampler's own
limit (0.375 of 48 kHz: 18 kHz).

## Candidates, to measure before choosing

1. **Brighter strikes in the ROM.** A stick or beater transient
   (a short full-band click), harder layers brighter, the snare's wires
   reaching higher, up to the ROM's 18 kHz. Target: the snare's PCM
   above 12.5 kHz near −25 dB (from −40), and its fold audible at 25 kHz.
   A real recorded snare carries that much; a kick and toms stay dark
   (their grit is Bits and pitch).
2. **A sampler's pitching at Resample.** Read the hit at the clock
   with the nearest sample (drop and repeat), as a fixed-clock sampler
   pitched its sounds, rather than band-limited at the host's rate:
   any Tune off 0 aliases, more as it goes up.
3. **A fixed reconstruction filter** (0033's loss): at Pitch: Clock a
   pitched-down hit's images pass a filter left at the base clock's
   cutoff, the ringing top a 707's tuned-down hit has.

## Acceptance criteria

- [x] Each candidate measured with the table's method; figures here (3 moved to 0036).
- [x] The chosen ones in, with tests that the clock's fold reaches the
      audible band by the measured amount.
- [x] ADR 0001 §3 / §5 updated.

## Progress (2026-12-08)

Candidate 1 is in (the user, 2026-12-08: "yes"). The difference
between clocks, as first measured, mixes the fold with the
reconstruction filter's roll-off and the hold's delay, so the source is
measured instead: its energy where a 25 kHz clock folds (12.5–18 kHz)
against where the fold lands and is heard (2–10 kHz). PCM layer alone,
the voice's default hit, DFT over the first 8192 samples:

| Hit | Before | After |
|---|---:|---:|
| Kick | −17 dB | −10 dB |
| Snare | −23 dB | −14 dB |
| Rim | −65 dB | −26 dB |
| Clap | −14 dB | −14 dB |
| Tom | −18 dB | −9 dB |
| Crash | −13 dB | −14 dB |
| Ride | −76 dB | −16 dB |
| Jingle | −10 dB | −10 dB |

Changes in `rom.rs`: a click (noise 2.5–18 kHz, a few ms) on kick,
snare, tom and rim; the snare's wires cornering at 8 kHz (from 5), the
rim's stick noise at 9 kHz (from 5) and its strike at 2.5 kHz (from
1.5) with partials to 14.7 kHz; crash and ride partials and noise to
17 kHz; partials stop at 17 kHz (from 15.5). `tests/rom.rs` holds each
hit's middle layer to a floor on the same ratio (two-pole filters, so
its figures differ from the DFT's); the old ROM fails it. The golden
renders are re-blessed.

Candidate 2 is in (the user, 2026-12-08). At Resample, through the DAC,
the PCM layer reads a whole stored sample per tick (`pcm.rs`,
`Sampler`), the hold telling it when the ticks fall (`Hold::edges`)
and taking its value as set (`Hold::tick_sampled`). The snare's PCM
alone, SP-12 clock, against the continuous read it replaces, in
2–10 kHz: at Tune 0 the difference is −18 dB (a tick's timing; −40 dB
below 2 kHz), at +5 −1.5 dB, +12 −1.3 dB, −7 −2.6 dB: the folds are
as loud as the hit's own top, which rises 1 to 3 dB. Tests: the hold
takes a sampled layer exactly (`vxn3-dsp/tests/hold.rs`); the sampler
drops and repeats stored samples bit for bit (`pcm.rs`); at Tune 0 it
plays as Pitch: Clock (29 dB), at +7 it doesn't (9 dB), and past the
DAC Pitch changes nothing (`tests/clock.rs`). Candidate 3 remains.

## Close-out (2026-12-08)

Candidates 1 (brighter strikes) and 2 (Resample as a sampler) landed
(a73eda1, 234f91e). Candidate 3, a fixed reconstruction filter, becomes
a kit's DAC design rather than a control (ADR 0002 §1) and moves to
0036.
