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

- [ ] `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `cargo doc` pass from a clean clone.
- [ ] CI runs them on macOS, Windows and Linux.
- [ ] A CLAP and a VST3 bundle build with `cargo silkscreen` and load in REAPER, silent.
- [ ] CLAUDE.md's setup and verification sections are true.
