---
id: "0013"
title: "Degradation: input filter, quantiser, reconstruction"
priority: high
created: 2026-12-07
epic: E003
depends: ["0012"]
---

## Summary

The input filter (weak, optional), the quantiser (4–16 bits, linear or µ-law companded) and the reconstruction filter (none, 2, 4 or 6 poles; cutoff fixed or tracking the clock) (ADR 0001 §5).

## Acceptance criteria

- [ ] µ-law's noise follows the signal's level (measured against linear at the same bits).
- [ ] The reconstruction filter's cutoff tracks the clock when set to, and holds when fixed.
- [ ] Each step bypassable, bit-transparent when bypassed.
