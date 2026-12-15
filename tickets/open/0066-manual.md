---
id: "0066"
title: "The manual"
priority: high
created: 2026-12-11
epic: E010
depends: ["0064"]
---

## Summary

A PDF manual written in Typst (`manual/`, built by a script), its
figures from the faceplate renders and from the engine: what vxn-3 is;
installing; the faceplate section by section; the kits by year and
what each machine's converter does; a voice's layers, Character and
Decay; Degrade; the gated reverb, the tape echo and the bus; pitched
voices and the note map; outputs; presets; a reference table of every
parameter from `PARAMETERS.md`; troubleshooting.

## Acceptance criteria

- [x] `manual/build.sh` makes `vxn-3-Manual.pdf`; figures regenerate
      from the code, not by hand.
- [x] Every host parameter appears in the reference, checked by a test.
- [ ] The user has read it; changes made.

## Progress (2026-12-12)

- `manual/build.sh` renders the editor's figures (the editor test
  `manual_figures`: the controls as they draw) and compiles
  `manual/vxn-3-manual.typ` to `target/manual/vxn-3-Manual.pdf` (needs
  typst; Jost from silkscreen-text). Chapters 1–11 in
  `manual/chapters/`, checked claim by claim against the ADRs and the
  code; chapter 12, the reference, laid out from generated data.
- Generated and checked by tests: `manual/generated/parameters.typ`
  (`codegen::typst`, with a test that every host parameter is in it),
  `regions.typ` (the layout's named areas, which the figures crop to)
  and `presets.typ` (the factory bank).
- Waiting on the user's read.
