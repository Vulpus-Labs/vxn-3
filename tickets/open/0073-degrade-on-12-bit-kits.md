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

- [ ] A scratch harness (or `scratch/degradation` extended) scores
      Degrade at 0, 0.5 and 1 per voice per kit, before and after
      candidate laws; figures in ADR 0001's Degrade section.
- [ ] The user picks a law from the figures; it lands, with the 1982
      and 1984 kits no harsher than now at full.
- [ ] Chapter 6's "Where you will hear it" rewritten from the new
      figures.
