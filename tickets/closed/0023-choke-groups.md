---
id: "0023"
title: "Choke groups"
priority: medium
created: 2026-12-07
epic: E006
depends: ["0003"]
---

## Summary

Each voice's choke group (none, 1–3); a hit chokes the others in its group with a 3 ms fade. Hats in group 1 by default (ADR 0001 §8).

## Acceptance criteria

- [x] A closed hat chokes a ringing open hat without a click.
- [x] A voice doesn't choke itself (its slots overlap as 0003 set).

## Close-out (2026-12-07)

- Choke Group (None, 1–3) per voice; the hats default to group 1. A hit fades every slot of the other voices in its group over 3 ms (a linear fade before the DAC; a stolen slot's faster 2 ms fade keeps its pace).
- `tests/choke.rs`: the closed hat (silenced) on an open hat ringing 200 ms in. Bit-identical before the choke; after the fade and the reconstruction filter (192 samples) the output is exactly 0. No click: the largest sample-to-sample step through the fade is 0.170 against the ringing hat's 0.255 over the same window. The open hat's slot is idle 144 samples (3 ms) after.
- A second open hat overlaps the first, as 0003 set; an open hat out of the group isn't choked; snare and clap in group 2 choke each other and not the hats.
- The drive's linear-phase half-band lets the choke in a few samples before it's heard, at a rounding (1 ulp at 19 samples): harmless, noted.
