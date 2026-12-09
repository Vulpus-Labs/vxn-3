---
id: "0057"
title: "The 1983 kit crushes, then fades"
priority: medium
created: 2026-12-09
epic: E008
depends: ["0055"]
---

## Summary

The TR-909 put an analogue VCA, and then a low-pass, after its 6-bit
DAC. 0055 set 1983 the other way round (*envelope, then degrade*) so
that 6 bits would be heard, and its tails cut short. The user
(2026-12-09): "Switch it around - crush then fade. Consider the role of
filters in the machines we're emulating."

## Acceptance criteria

- [x] 1983 at *degrade, then envelope*; the kit's comment and ADR 0002
      §1 say why, with the source.
- [x] Scored: 8 → 6 on the 1983 kit (`-- bits`, `BITS.md`), and the kit
      against 1984 and 1980 (`-- kits`); Balance's table re-blessed.
- [x] The machines' filters looked up, and what vxn-3 lacks of them put
      to the user.

## Close-out (2026-12-09)

1983 is at *degrade, then envelope* (`def::KITS`); ADR 0002 §1 records
why, with the cost: 8 → 6 now scores 0.0–0.4 dB on its hats and
cymbals (`BITS.md`, three 1983 rows a voice). Against 1984 it scores at
least 1.5 dB (ride), against 1980 2.9 (closed hat); the open hat and
crash no longer cut. Balance re-blessed: 1983's column moved under
0.1 dB.

The machines' filters, looked up (forum and magazine sources, none
checked against a schematic) and put to the user:

- TR-909 cymbals: DAC, VCA, then a fixed analogue low-pass. vxn-3 has
  this: the fixed 2-pole reconstruction.
- LM-1 and `LinnDrum`: the kick, toms and congas through a 4-pole
  low-pass (a CEM3320 on the tom card) that closes as the hit decays,
  to take out the 8-bit noise in the tail. vxn-3 has no such filter.
- SP-1200: outputs 1–2 through an SSM2044 low-pass that starts open
  and closes over about 200 ms; 3–6 fixed low-passes; 7–8 none, by
  forum reports. vxn-3 has no dynamic filter.
- MPC3000: a 2-pole Butterworth near 26 kHz before the jacks, near
  transparent. vxn-3's 1990 already near clean.
- Anti-aliasing when the ROM was recorded: the ROM's hits are
  band-limited to 16 kHz; the input filter moves 1983's 6-bit score by
  none of it (0.1–0.4 dB).
