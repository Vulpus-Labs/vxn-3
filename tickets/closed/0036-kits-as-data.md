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

- [x] The kits' data, with the first set's years, starting from the
      current defaults; the 1980 kit with no DAC.
- [x] A voice plays its kit's voicing; changing its Kit mid-note
      doesn't click (see the close-out: a DAC switch steps).
- [x] A fixed reconstruction filter as a kit's DAC design, measured
      (a pitched-down hit's images) into ADR 0001 §5.
- [x] ADR 0002 updated.

## Close-out (2026-12-08)

Landed with 0037, as one change: once a kit's controls stop being
host parameters, the engine has to own them. `def.rs` marks them
(`.kit()`) and declares `KITS` (1980, 1982, 1984, 1987, 1988; the
default 1984); `codegen` checks each kit names only kit controls with
values that fit, and generates `KIT_VALUES`. `Drums::set` plays a
voice's Kit through the voice's own setters, and the machine's Kit
through the kit-wide globals. The DAC's design moved per voice, with
`dac_recon_fixed`: the image test in `tests/clock.rs` (−59 dB fixed,
−83 tracking). `tests/kits.rs`: a voice's kit sets its own controls
and no one else's; every kit sounds and differs; Decay +1 doubles the
fall; a mid-note change. That last: to 1987, no larger step than the
note's own; to 1980, 1.45× the largest, as every layer leaves the DAC
at once. A crossfade on the DAC switches would smooth it; noted for
0040, where kits are played.
