---
id: "0045"
title: "The ROM's velocity layers and round-robin heard; Accent becomes Sensitivity"
priority: medium
created: 2026-12-08
epic: E008
depends: ["0010", "0022", "0030", "0036"]
---

## Summary

The user (2026-12-08) asked what became of the ROM's velocity layers
and round-robin: built (0010, 0030), then unheard, as no kit set
Velocity → PCM and round-robin played only above Variation 0. They
chose: the kits set Velocity → PCM; Accent moves the ROM layer too; ROM
kits round-robin. Then: "maybe rename to SENS", Accent at 0 meaning
velocity does nothing.

## Acceptance criteria

- [x] The ROM kits set Velocity → PCM (1982, 1987 100 %; 1988 60 %).
- [x] A kit's PCM Round Robin (voice id 79, kit-only) steps the PCM
      layer through its variants at Variation 0; on in 1982, 1987, 1988.
- [x] Accent, renamed Sensitivity (SENS), scales Velocity → PCM and
      moves a softer hit to a softer strike; at 0 velocity reaches
      nothing.
- [x] Tests: the layer function; a soft hit darker at full
      Sensitivity, bit-identical at 0; no step of the layers' own
      across velocity; round-robin's cycle; Balance re-measured.

## Close-out (2026-12-08)

Variation stays the user's: a kit can't set a host parameter without
overwriting it, so round-robin is the kit's own switch and Variation
still adds on top. The key stays `accent` (id and ledger unchanged);
only the names moved. At full Sensitivity the PCM layer's soft hit is
3 dB darker (`tests/accent.rs`). ADR 0001 §8, ADR 0002 §1.

Then (the user, 2026-12-08): "Round-robin needs to be controlled by
VARY, i.e. no variation if VARY = 0." PCM Round Robin is retired (id 79
stays in the ledger, never reissued; it was kit-only, so no host saw
it): the variants follow Variation alone, as 0030 built them. Balance
re-measured on variant 0.
