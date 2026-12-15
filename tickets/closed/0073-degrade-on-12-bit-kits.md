---
id: "0073"
title: "Degrade heard on the 12-bit kits' kick and toms"
priority: medium
created: 2026-12-15
epic: E010
depends: []
---

## Summary

Degrade barely moves the kick, toms, cowbell and claves on 1987, 1988
and 1990: they have little top end for a slower clock to affect, and 12
bits less 4 leaves 8. The manual says so, but an outside review
(2026-12-15) expects it to feel broken. Measure first (CLAUDE.md), then
decide whether Degrade should take a share of each kit's bits (e.g. up
to 6 of 12) rather than a fixed 4, or do something else to low voices.

## Acceptance criteria

- [x] A scratch harness (or `scratch/degradation` extended) scores
      Degrade at 0, 0.5 and 1 per voice per kit, before and after
      candidate laws; figures in ADR 0001's Degrade section.
- [x] The user picks a law from the figures; it lands, with the 1982
      and 1984 kits no harsher than now at full.
- [x] Chapter 6's "Where you will hear it" rewritten from the new
      figures.

## Progress (2026-12-15)

Measured with `scratch/audibility` (`-- macros degrade`, and a new
`-- residual`: what Degrade at 1 adds, as the difference from the voice
as voiced, in dB under it, whole / above 2 kHz). Two laws for the bits
lost at full, each kit starting at 12 / 8 / 6 bits:

- *current*: 4 fewer everywhere (8 / 4 / 2);
- *to 4*: down to 4, at least 2 fewer (4 / 4 / 4).

0035's score, Degrade at 1, 1987 / 1988 / 1990:

| Voice | current | to 4 |
|---|---|---|
| Kick | 0.0 / 0.0 / 0.1 | 0.2 / 0.3 / 1.2 |
| Low Tom | 0.0 / 0.0 / 0.1 | 0.2 / 0.2 / 0.3 |
| Cowbell | 0.0 / 0.0 / 0.0 | 0.3 / 0.2 / 0.2 |
| Rim | 0.4 / 0.1 / 0.3 | 1.3 / 1.3 / 43.3 (broken) |

Residual, Degrade at 1 (dB under the hit, whole / above 2 kHz):

| Voice | current | to 4 |
|---|---|---|
| Kick 1987 | −28 / −35 | −24 / −29 |
| Kick 1990 | −24 / −27 | −20 / −23 |
| Low Tom 1987 | −27 / −35 | −22 / −27 |
| Cowbell 1987 | −15 / −25 | −14 / −23 |

(The noisy voices' residuals are near 0 dB under either law: slowing
the clock decorrelates their noise, so the figure means nothing there.)

Findings:

- The score weights bands by power, so it can't hear grit above a
  kick's fundamental; but the residual agrees that bits are a weak
  lever on these voices. At "Degrade, then envelope" the oscillator is
  quantised before its envelope, so 4 bits on a sine leaves harmonics
  about 26 dB down whatever the hit: 4 bits instead of 8 adds ~4 dB.
- *To 4* breaks 1990's rim (it quantises to silence as it decays) and
  makes 1983's cymbals gentler (6 to 4, not 2).
- Listening renders (clean, current at 1, to 4 at 1; each twice) for
  the kick, toms and cowbell at 1987–1990 were made for the user.

Waiting on the user's ear: keep the law, take 12-bit kits further, or
reach the low voices another way.

## Close-out (2026-12-15)

The user heard the renders and kept the current law (4 bits fewer at
full, everywhere); nothing in the engine changed. The figures went into
ADR 0002 §4 (where Degrade's measurements live, not ADR 0001) as a
"Revisited (0073)" paragraph, with the reason the deeper law was
dropped. Chapter 6's "Barely" entry now gives the kick's residual and
says the deeper law was tried, so the gentle low end reads as
deliberate. `scratch/audibility -- residual` stays for later
measurement.
