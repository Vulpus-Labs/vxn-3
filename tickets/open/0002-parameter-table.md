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

- [ ] The engine and the editor read parameters by generated, typed names; no runtime lookup by string.
- [ ] `PARAMETERS.md` lists every parameter with its range, curve and default.
- [ ] A build-time error names a duplicate or missing parameter and the fix.
