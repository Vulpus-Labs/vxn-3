---
id: "0037"
title: "The parameter list shrinks to the exposed set"
priority: high
created: 2026-12-08
epic: E008
depends: ["0035", "0036"]
---

## Summary

The parameters become what's exposed (ADR 0002 §3; the user,
2026-12-08). What a kit sets comes out of the declaration; its ids are
retired in the ledger, never reissued. A voice gains Decay (all its
layers' decays together).

## Acceptance criteria

- [x] The parameters are only the exposed set (the declaration keeps
      the kit's controls, marked); `PARAMETERS.md` and the ledger
      re-blessed, every line kept.
- [x] The engine reads everything else from the voice's kit.
- [x] ADR 0001 §10 and ADR 0002 updated with the count.

## Close-out (2026-12-08)

226 parameters, from 578: 16 globals and 15 a voice (ADR 0002 §3).
`Param::index` is now `Option<ParamIndex>` (a kit's control has none)
and `Param::slot` addresses every control; the engine keeps values by
slot and `Drums::set` takes a typed control, which tests use for a
kit's. No id was retired after all: a kit's control keeps its id,
reserved in the ledger; the DAC's four globals (400–403) are retired,
and their per-voice successors and the two Kits are new lines. The
faceplate drops what isn't a parameter (its build refuses one); the
voice page is a stopgap until 0039. The golden renders and snapshots
are re-blessed: the default kit, 1984, puts every layer through its
DAC.
