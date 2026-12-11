---
id: "0038"
title: "Macros"
priority: medium
created: 2026-12-08
epic: E008
depends: ["0037"]
---

## Summary

The macros (ADR 0002 §4): kit-wide (Age, Room, Punch, Tone, to be
confirmed by the user) and one or two per voice, the snare's Weight,
Crack and Size the model (0024). Each offsets the kit's values; at 0 the
kit plays as voiced.

## Acceptance criteria

- [x] The user has chosen the macros; ADR 0002 §4 updated.
- [x] On the faceplate: kit-wide ones in the header or column, a
      voice's in its voice panel (0041). (Character sits in the
      panel's top row, beside Decay, not under the chain.)
- [x] Each measured with 0035's score: every macro audible over its
      range on every kit.

## Progress (2026-12-08)

- Each voice's Character (ADR 0002 §4), parameter 77: Body/Noise,
  Body/PCM, Sweep, Snap or Band by voice. It began as Balance, body
  against noise, which did nothing on single-layer voices.
- Balance's ends are as loud as each other at every kit (the user,
  2026-12-08): a measured tilt per voice and kit, the first layer
  against the rest (ADR 0002 §4, `tests/balance.rs`).
      (Degrade, where the score can't hear it, by the user's ear: ADR
      0002 §4.)

## Close-out (2026-12-11)

- The user's choice: one kit-wide macro, Degrade (first called Age,
  renamed as a DAC's clock doesn't slow with age), and one a voice,
  Character. Room, Punch and Tone were dropped, as each voice's
  controls, the reverb and the bus already reach what they would.
- The snare's Weight and Crack fold into its Character
  (`Character::WeightCrack`, "Weight/Crack"): the Body/Noise balance,
  the body lower and a low shelf toward −1, more transient toward +1.
  Size is gone. Ids 300–302 are retired in the ledger; `macros.rs`
  and the reverb's hold scale went with them. The snare's tilt is
  re-solved (`tests/balance.rs`); `tests/macros.rs` checks each end
  against the moves by hand, and that 0 plays as voiced.
- Degrade, global 304, 0–1 (`DEGRADE_*` in `def.rs`): through the
  DAC, up to 4 bits fewer (`Quantiser::fractional`) and the clock an
  octave slower; past it,
  30 cents off pitch, a 10-cent wander and hiss 24 dB under each
  analogue layer. The return's DAC loses the bits too. At 0 the
  goldens are unchanged.
- Measured on every kit (`scratch/audibility -- macros`), figures in
  ADR 0002 §4. The score doesn't hear Degrade on the 12-bit kits'
  drums or on 1980; neither more of it nor Clip Drive changed that. The user
  auditioned it in REAPER and kept it.
- Faceplate: DEGRADE between KIT and MODERN under the bus, Master
  moved into the bus's row, the snare's three knobs removed; plate re-baked
  and snapshots re-blessed.
