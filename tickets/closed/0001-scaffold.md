---
id: "0001"
title: "Scaffold the workspace"
priority: high
created: 2026-12-07
epic: E001
depends: []
---

## Summary

Create the workspace as ADR 0001 §1 lays it out: `vxn3-dsp`, `vxn3-engine` (depending only on `silkscreen-bridge` and `vxn3-dsp`), `vxn3` and `vxn3-plugin`, with silkscreen from one git tag and the commented `[patch]` for a sibling checkout. Nothing private: the repository builds from a clean clone. CI on GitHub Actions builds, lints and tests on macOS, Windows and Linux.

## Acceptance criteria

- [x] `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `cargo doc` pass from a clean clone.
- [x] CI runs them on macOS, Windows and Linux.
- [x] A CLAP and a VST3 bundle build with `cargo silkscreen` and load in REAPER, silent.
- [x] CLAUDE.md's setup and verification sections are true.

## Progress (2026-12-07)

- Workspace on silkscreen v0.3.5 from the template's pattern:
  `vxn3-dsp` (empty until 0029), `vxn3-engine` (`Drums`, silent),
  `vxn3` (a placeholder faceplate with one Level knob, its snapshot)
  and `vxn3-plugin` (`labs.vulpus.vxn3`, CLAP features instrument, drum
  machine, stereo).
- `unsafe_code` is `deny`, not `forbid`: the CLAP export macro allows
  it locally.
- The bundles build; `clap-validator` passes (18 tests, 3 skipped:
  preset discovery, which vxn-3 doesn't offer) and Steinberg's
  validator passes (47 tests). Both installed.
- CI green on all six jobs (run 47826276807). The first macOS attempt
  was never given a runner and timed out; a re-run passed.

## Close-out (2026-12-07)

The user loaded vxn-3 in REAPER: it loads, silent. Everything else as
the progress note says.
