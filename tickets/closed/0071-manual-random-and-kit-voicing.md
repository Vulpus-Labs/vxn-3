---
id: "0071"
title: "The manual's Random, and the kits' voicing named as such"
priority: high
created: 2026-12-15
epic: E010
depends: []
---

## Summary

An outside review (2026-12-15) read the manual as saying presets hold
state the panel can't show. They don't: Body Decay, Noise Tune, PCM Hit
and the other layer controls are kit data (`.kit()`, ADR 0002 §3), not
host parameters, and presets don't store them. Two things misled it:

- Chapter 10 says Random can change "a wave, filter or ROM hit".
  `random::rule` only moves exposed parameters, and none of them is a
  wave, filter or hit, so that can't happen. The `STEP_CHANCE` doc
  comment in `crates/vxn3/src/random.rs` says the same.
- The reference prints each kit's voicing, and each voice's own
  voicing, under parameter-like names beside the real parameters.

## Acceptance criteria

- [x] Chapter 10's Random says what it does: which stepped controls can
      move, if any do; `STEP_CHANCE`'s comment matches (or the constant
      goes if nothing stepped is varied).
- [x] The reference's kit and voice tables sit under a heading that says
      they are the kits' voicing, set by the kit, with no control and
      not stored in presets.
- [x] No other chapter names a kit-voicing value as if it were a
      control.

## Close-out (2026-12-15)

- Random never moved a stepped control: every stepped host parameter is
  Keep, Preset or Kit in `random::rule`, so the `STEP_CHANCE` branch
  was dead. It and the constant are gone; `Rule::Vary` nudges only, and
  `tests/presets.rs` (`varies_only_continuous_controls`) fails, naming
  the parameter, if a stepped one is ever ruled Vary.
- Chapter 10's Random no longer mentions waves, filters or hits.
- Chapter 12: "Voices' own defaults" lists only parameters (Note,
  Choke Group, Reverb Send); a new "The kits' voicing" section says
  what voicing is (no control, not seen by the host, not in presets)
  and lists each voice's starting voicing under it.
- No other chapter names a voicing value as a control (checked by
  grep). `PARAMETERS.md` already separates "Set by the kits".
