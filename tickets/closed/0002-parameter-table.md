---
id: "0002"
title: "The parameter table"
priority: high
created: 2026-12-07
epic: E001
depends: ["0001"]
---

## Summary

A typed parameter table generated at build time (ADR 0001 §10): per voice its layers (level, tune, decay and kind-specific controls), each layer's degradation, the chain, send, accent depth, choke group and note; then the reverb, bus and macros. `PARAMETERS.md` written from it. Ids fixed from the first public build; new parameters go at the end.

## Acceptance criteria

- [x] The engine and the editor read parameters by generated, typed names; no runtime lookup by string.
- [x] `PARAMETERS.md` lists every parameter with its range, curve and default.
- [x] A build-time error names a duplicate or missing parameter and the fix.

## Close-out (2026-12-07)

A new crate, `vxn3-params`, holds one declaration (`src/def.rs`) and
the generator (`src/codegen.rs`). Its build script writes the typed
names (`Voice`, `VoiceParam`, `Global`, `Param`); `vxn3`'s build script
writes the `ParamSpec` table from the same declaration. The engine keeps
its values in an array indexed through `Param::from_index`; the editor's
level knob binds `Param::Global(Global::Master)`.

`PARAMETERS.md` (repo root) and `ids.ledger` are generated and checked
by tests. 715 parameters: 29 globals and 49 per voice. ADR 0001 §10
describes the scheme.

The tom voices' Body Tune defaults were dropped: Body Tune is an offset
from the voice's own pitch, which the engine holds (0003).
