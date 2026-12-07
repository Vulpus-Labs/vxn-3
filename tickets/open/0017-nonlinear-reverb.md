---
id: "0017"
title: "Non-linear reverb program"
priority: medium
created: 2026-12-07
epic: E004
depends: ["0016"]
---

## Summary

A dense multi-tap diffusion network with a flat or rising amplitude envelope over the hold, deterministic, the default mode (ADR 0001 §6).

## Acceptance criteria

- [ ] Flat and rising envelopes measured over the hold.
- [ ] Deterministic: a bit-exact render test.
- [ ] Cost recorded.
