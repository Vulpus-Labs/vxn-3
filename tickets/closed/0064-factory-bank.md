---
id: "0064"
title: "A factory bank by style"
priority: high
created: 2026-12-11
epic: E010
depends: []
---

## Summary

Factory presets in silkscreen's bank (`presets/factory/<Category>/
<Name>.preset`, embedded by `silkscreen_build::FactoryBank`), by style:
Electro, House, Hip-hop, Pop, Experimental, and Init. Each sets the
machine's Kit, mixes kits voice by voice, and sets Character, Degrade,
the reverb, echo and bus as the style wants. Drafted, then auditioned
by the user in a host.

## Acceptance criteria

- [x] The bank builds and shows in the preset browser, read-only.
- [x] A test loads every preset against the parameter table: every id
      known, every value in range, every preset distinct from Init.
- [x] About four to six a style; names and comments say what each is.
- [x] The user has auditioned them; changes made.

## Progress (2026-12-12)

- The browser's Random (silkscreen always offers it) scrambled mute,
  solo and the pitch channels. The user chose to have it vary a factory
  kit: `src/random.rs`, tested in `tests/presets.rs` (setup kept, values
  in range, 40 seeds within 2.9 dB of Init, peaks under 0 dBFS). ADR
  0001's "No Randomise" superseded; the manual's presets chapter says
  what Random does.
- Electro gains "1969" (the user): 1980's kit voiced as the first
  rhythm box the Sisters of Mercy's Doktor was named for, within what a
  preset reaches (Character, Decay, Tune, Tilt, the plate). +1.3 dB
  from Init, peak −1.1 dBFS. A 27th preset reshuffles which preset
  each of Random's 40 seeds varies, and four now land 4.3–6.4 dB under
  Init (Pitched Metal, Freestyle, Boom Kick, Trap Room): Random's
  loudness wasn't held, only the old seeds' picks were.
  The user chose to allow it: Random's sounds may sit 7 dB from Init
  (`RANDOM_LOUDNESS_DB`), the presets' own 4 dB. The 40 seeds now fall
  within 6.4 dB.

## Close-out (2026-12-12)

- 27 presets in six categories (`presets.rs`, written to
  `presets/factory/` by `VXN3_BLESS=1 cargo test -p vxn3 --test
  presets`): Init; Electro, House, Hip-hop and Pop five each, Electro
  six with 1969; Experimental five. Embedded by
  `silkscreen_build::FactoryBank`; `check_factory` passes; none equals
  Init.
- Every preset's groove within 4 dB of Init's loudness and peaking
  under 0 dBFS (`tests/presets.rs`).
- The browser's Random varies a factory kit (`src/random.rs`, ADR 0001
  superseded on presets).
- The manual's table of the bank is generated from the drafts
  (`manual/generated/presets.typ`).
- The user auditioned the bank in REAPER: "It's all sounding good."
