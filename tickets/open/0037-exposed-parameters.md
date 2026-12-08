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

- [ ] The declaration holds only the exposed set; `PARAMETERS.md` and
      the ledger re-blessed, every retired line kept.
- [ ] The engine reads everything else from the voice's kit.
- [ ] ADR 0001 §10 and ADR 0002 updated with the count.
