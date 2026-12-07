---
id: "0025"
title: "Note map with MIDI learn"
priority: medium
created: 2026-12-07
epic: E006
depends: ["0003", "silkscreen 0029"]
---

## Summary

Each voice's note as a parameter, defaulting to the GM drum map, with learn: arm a voice, play a note (ADR 0001 §8).

## Acceptance criteria

- [x] Learn sets the note and is undoable.
- [x] Notes outside the map are ignored.
- [x] The map saves and loads with the patch.

## Close-out (2026-12-07)

The map and the Note parameters were 0003's. Learn needed silkscreen:
nothing in a plugin could turn a played note into an undoable edit, so
silkscreen 0029 added note learn (`LastNote`, `LearnButton`,
`Edit::set_learning`). Here the engine reports every note-on, mapped or
not, as engine value 0 (`vxn3_params::LAST_NOTE_VALUE`); notes outside
the map play nothing but still reach learn. Tests: the engine's
unmapped note reaching the value; the editor learning the kick's note
over vxn-3's own table as one undo step, and the learnt note through a
preset's text and a host state load. The learn buttons go on the voice
pages in 0027. ADR 0001 §8 records it.
