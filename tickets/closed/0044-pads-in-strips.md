---
id: "0044"
title: "The pads in the strips, with a selected lamp and a hit lamp"
priority: medium
created: 2026-12-08
epic: E007
depends: ["0041"]
---

## Summary

The user (2026-12-08): "We can now I think move the drum
selection/manual trigger and trigger LED into the channel strip itself.
Two LEDs, one red (for selected) and one green (for triggering) which
goes amber if triggered but muted."

## Acceptance criteria

- [x] Each voice's pad (select and audition) at the top of its strip;
      the header's row of pads gone.
- [x] A red lamp lit while the voice is selected.
- [x] A hit lamp, green on each hit, amber when the voice isn't heard.
- [x] Snapshots: each page, a hit heard and a hit muted.

## Close-out (2026-12-08)

`PadLamp` draws silkscreen's tab body and the two lamps itself. The
strip's knob rows went from 52 to 48 px (26 px knobs) to fit the pad.
"Muted" includes a voice left out by solo, as the engine's `heard`
rule has it. The presets moved to the middle of the header. ADR 0001
§9.
