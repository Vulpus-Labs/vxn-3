---
id: "0025"
title: "Note map with MIDI learn"
priority: medium
created: 2026-12-07
epic: E006
depends: ["0003"]
---

## Summary

Each voice's note as a parameter, defaulting to the GM drum map, with learn: arm a voice, play a note (ADR 0001 §8).

## Acceptance criteria

- [ ] Learn sets the note and is undoable.
- [ ] Notes outside the map are ignored.
- [ ] The map saves and loads with the patch.
