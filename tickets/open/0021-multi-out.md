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

- [ ] REAPER shows fifteen stereo outputs; each voice's port carries that voice alone.
- [ ] With only the main port connected, the plugin behaves as before.
