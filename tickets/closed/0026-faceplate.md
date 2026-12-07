---
id: "0026"
title: "The faceplate"
priority: medium
created: 2026-12-07
epic: E007
depends: ["0002"]
---

## Summary

An original faceplate in the vxn family's solid hardware look, drawn as SVG: the strip of fourteen voice pads, the selected voice's three layers with their degradation, the chain, accent and choke; the reverb and bus fixed at the side; the snare macros (ADR 0001 §9). No copied skins.

## Acceptance criteria

- [x] The layout is checked with the user from a rendered PNG before wiring.
- [x] PNG snapshots of each voice page.

## Close-out (2026-12-07)

The layout was drafted in a scratch generator, reviewed from rendered
PNGs and approved by the user, then moved into `crates/vxn3`:
`layout.rs` (the generator), `build.rs` (renders the faceplate and
writes every control's binding into `faceplate::Controls`, so an
unbound control fails the build), `tests/faceplate.rs` (the committed
`vxn3.svg` must be the layout's output). `scratch/faceplate` is gone.
`tests/editor.rs` snapshots all fifteen pages (`page_00`–`page_14`),
reached through their tabs. ADR 0001 §9 records the result.
