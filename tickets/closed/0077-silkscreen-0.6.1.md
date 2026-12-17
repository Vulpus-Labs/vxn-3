---
id: "0077"
title: "silkscreen 0.6.1, and its helpers for our own code"
priority: medium
created: 2026-12-16
depends: ["silkscreen 0045"]
---

## Summary

silkscreen 0.6.1 provides several things vxn-3 wrote for itself. Take the
release and use them.

## Acceptance criteria

- [x] The tag is bumped in `Cargo.toml`, `CLAUDE.md`'s install command and
      the release workflow.
- [x] `MachineKit` in `kit.rs` sets its params with `Edit::commit`.
- [x] `kit_list`'s placement uses `panel::beside`.
- [x] `GainReduction` uses the telemetry change tracker.
- [x] `Audition` is silkscreen's action binding, if its tooltip can be
      kept.
- [x] Editor and engine tests pass, and no snapshot changes.

## Notes

By silkscreen's changelog, going from 0.5.2 to 0.6.0 needs no code
changes: its one break is in the bundling tool's library. 0076 may have taken the tag to 0.6.0 first.

## Close-out (2026-12-17)

Landed on silkscreen v0.6.1, the real tag (no `[patch]`), in `Cargo.toml`,
`CLAUDE.md`, and `SILKSCREEN_TAG` in `ci.yml` and `release.yml`; all nine
silkscreen crates in `Cargo.lock` resolve to it from git.

- `kit.rs`: `set_all` commits each Kit with `Edit::commit`, inside the same
  `group`, so it is still one undo step.
- `kit_list` places its list with `panel::beside`, with the width and the
  seven-row height it had. `List::beside` was not used: it opens below once
  four rows fit, where the present list opens below only if all seven do.
  For the Kit control in the 1120 by 640 window the rect is identical to the
  old arithmetic (checked by comparing the two); the `kit_list_1x` snapshot
  is unchanged. They differ only where the control is outside the window or
  the window is too short for the list, which the layout never has.
- `gr.rs`: `GainReduction` keeps a `GenerationTracker`; it is still
  recorded only once a reading exists.
- `pad.rs`: `Audition` is now `pad::audition(voice)`, an `ActionButton` with
  the same action, velocities, Shift value and tooltip text; the layout
  generator emits it. A test pins the tooltip (it passes on the old code
  too). The button attaches to the same `button.*` control.

