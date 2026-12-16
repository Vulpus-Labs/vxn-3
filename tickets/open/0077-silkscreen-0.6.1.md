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

- [ ] The tag is bumped in `Cargo.toml`, `CLAUDE.md`'s install command and
      the release workflow.
- [ ] `MachineKit` in `kit.rs` sets its params with `Edit::commit`.
- [ ] `kit_list`'s placement uses `panel::beside`.
- [ ] `GainReduction` uses the telemetry change tracker.
- [ ] `Audition` is silkscreen's action binding, if its tooltip can be
      kept.
- [ ] Editor and engine tests pass, and no snapshot changes.

## Notes

By silkscreen's changelog, going from 0.5.2 to 0.6.0 needs no code
changes: its one break is in the bundling tool's library. 0076 may have taken the tag to 0.6.0 first.
