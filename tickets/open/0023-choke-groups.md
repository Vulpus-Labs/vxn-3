---
id: "0023"
title: "Choke groups"
priority: medium
created: 2026-12-07
epic: E006
depends: ["0003"]
---

## Summary

Each voice's choke group (none, 1–3); a hit chokes the others in its group with a 3 ms fade. Hats in group 1 by default (ADR 0001 §8).

## Acceptance criteria

- [ ] A closed hat chokes a ringing open hat without a click.
- [ ] A voice doesn't choke itself (its slots overlap as 0003 set).
