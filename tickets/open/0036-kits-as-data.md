---
id: "0036"
title: "Kits as data, and a voice's Kit"
priority: high
created: 2026-12-08
epic: E008
depends: ["0035"]
---

## Summary

A kit's voicing as typed data (ADR 0002 §1–2): every voice's layers,
chain and DAC, the DAC's design, reverb, gate, return and bus. Generated
and checked at build time; a missing or out-of-range value names the
kit, voice and field. A voice's Kit parameter picks its voicing and
DAC; the global Kit sets every voice's and picks the kit-wide parts.
The DAC gains a fixed reconstruction filter as a kit's choice (0034's
third candidate).

## Acceptance criteria

- [ ] The kits' data, with the first set's years, starting from the
      current defaults; the 1980 kit with no DAC.
- [ ] A voice plays its kit's voicing; changing its Kit mid-note
      doesn't click.
- [ ] A fixed reconstruction filter as a kit's DAC design, measured
      (a pitched-down hit's images) into ADR 0001 §5.
- [ ] ADR 0002 updated.
