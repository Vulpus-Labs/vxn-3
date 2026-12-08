---
id: "0052"
title: "Pitched notes in the engine and the parameters"
priority: medium
created: 2026-12-08
epic: E009
depends: []
---

## Summary

ADR 0004 §1–5 in `vxn3-params` and `vxn3-engine`: each pitched voice's
Pitch Channel and Glide, the note map's channel table, the hit's ratio
from its note, mono pitched hits and glide.

## Acceptance criteria

- [ ] The declaration can give a parameter to named voices, checked at
      build time; `pitch_channel` (80, patch state) and `glide` (81) on
      the kick and toms only. Ledger and `PARAMETERS.md` re-blessed.
- [ ] A note on a voice's Pitch Channel plays it with its body at the
      note's frequency, on every kit, within ±24 semitones of its own
      pitch; the note map is skipped for that channel. Measured: the
      body's settled pitch within 1 cent of the note.
- [ ] At Pitch: Clock the DAC's clock follows the note (an image test as
      `tests/clock.rs`'s).
- [ ] A pitched hit fades the voice's sounding hits over 3 ms; a Note
      hit keeps two slots.
- [ ] Glide slides from the sounding hit's note to the new one over
      Glide, in semitones; from rest it starts on its note.
- [ ] Channel 10 and unpitched channels play the note map as before; the
      goldens don't move.
- [ ] Body Detune on the toms settled by ear (ADR 0004, open questions).
- [ ] No allocation or lock on the audio thread; the kit's cost within
      noise (`tests/cost.rs`).
