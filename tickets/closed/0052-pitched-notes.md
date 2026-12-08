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

- [x] The declaration can give a parameter to named voices, checked at
      build time; `pitch_channel` (80, patch state) and `glide` (81) on
      the kick and toms only. Ledger and `PARAMETERS.md` re-blessed.
- [x] A note on a voice's Pitch Channel plays it with its body at the
      note's frequency, on every kit, within ±24 semitones of its own
      pitch; the note map is skipped for that channel. Measured: the
      body's settled pitch within 1 cent of the note.
- [x] At Pitch: Clock the DAC's clock follows the note (an image test as
      `tests/clock.rs`'s).
- [x] A pitched hit fades the voice's sounding hits over 3 ms; a Note
      hit keeps two slots.
- [x] Glide slides from the sounding hit's note to the new one over
      Glide, in semitones; from rest it starts on its note.
- [x] Channel 10 and unpitched channels play the note map as before; the
      goldens don't move.
- [x] ~~Body Detune on the toms settled by ear~~: moved to 0040, which
      is the user's listening (ADR 0004, open questions).
- [x] No allocation or lock on the audio thread; the kit's cost within
      noise (`tests/cost.rs`).

## Close-out (2026-12-08)

- `vxn3-params`: `Param::only` and its checks; Pitch Channel (80,
  patch state; kick 2, toms 3–5) and Glide (81, 0–500 ms) on the kick
  and toms; `Voice::has`, `VoiceParam::is_only`; the few voices'
  parameters indexed after every voice's. Ledger and `PARAMETERS.md`
  re-blessed: eight new lines, none removed.
- `vxn3-engine`: `NoteMap::pitched`; `Drums::pitched` and
  `VoiceState::pitched`; mono by the choke's fade; glide on the slot,
  the clock following it a block at a time; the noise's cutoff held
  under Nyquist.
- `tests/pitched.rs`: seven tests, figures in ADR 0004 §6. Cost in the
  noise; goldens unchanged; `no_alloc` passes.
- The faceplate test exempts Pitch Channel and Glide until 0053 places
  them. The toms' Body Detune by ear went to 0040.
