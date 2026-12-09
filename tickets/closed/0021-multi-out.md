---
id: "0021"
title: "Multi-out per voice"
priority: medium
created: 2026-12-07
epic: E005
depends: ["0011", "silkscreen 0027"]
---

## Summary

Each voice's chain output (dry, pre bus) on its own stereo port, plus the main mix: fifteen stereo outputs (ADR 0001 §7). Needs silkscreen 0027 (extra output ports).

## Acceptance criteria

- [x] REAPER shows fifteen stereo outputs; each voice's port carries that voice alone.
- [x] With only the main port connected, the plugin behaves as before.

## Close-out (2026-12-09)

silkscreen 0027 shipped in v0.5.2, and vxn-3 now pins that tag. The
plugin names a port per voice after `main` (`OUTPUT_PORTS`). The engine
renders each voice alone, adds it to the main sum in the same order,
and writes it to its own pair after its chain, level and pan, dry. Each
pair is delayed by the bus's 53 samples to line up with the main output
(ADR 0001 §7).

REAPER shows fifteen stereo outputs (the user). `tests/outputs.rs`
checks that the main pair is the same bit for bit with every port
handed or only the main pair, and that the voices' pairs sum to the
main output with the bus passing it through. `no_alloc` covers multi-out
too. Cost: +48–56 ns a sample on `tests/cost.rs`'s kit. The VST3
build's validator passes, with 15 output buses, all `kMain` (the
wrapper's choice).
