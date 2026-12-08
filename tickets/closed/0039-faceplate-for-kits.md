---
id: "0039"
title: "The faceplate for kits and the smaller set"
priority: medium
created: 2026-12-08
epic: E008
depends: ["0037", "silkscreen 0032"]
---

## Summary

The faceplate redrawn for ADR 0002: a global Kit, each voice's Kit,
the macros, and the voice pages cut to the exposed set. The user
(2026-12-08): a voice's controls look like a pop-up from its mixer
strip, not a page of its own; find what silkscreen offers for one
(its overlays) and ticket there what's missing.

## Acceptance criteria

- [x] Every parameter reachable; nothing on the faceplate that isn't
      one.
- [x] Snapshots re-blessed and inspected.

## Close-out (2026-12-08)

Done ahead of 0038, at the user's word ("do the pop-up faceplate
first"), so it no longer depends on it. silkscreen had no pop-up that
could hold faceplate controls, so silkscreen 0032 added pop-up page
groups. The mixer is the base faceplate; each strip's tab opens its
voice's pop-up: Kit, Decay, the chain, the snare's macros, and the note
with LEARN (ADR 0001 §9, "As built (0039)"). The pads stopped being
tabs, so playing one doesn't open or close anything. A new test,
`every_parameter_is_on_the_faceplate`, checks the first criterion.
Snapshots re-blessed and looked at: the mixer, each voice's pop-up,
the pads, the meters.

0038 adds its macros to the pop-up: each voice's page has room to the
right of its chain, where the snare's sit.

Until silkscreen tags 0.5.0 with 0032, `Cargo.toml`'s `[patch]` points
at a sibling silkscreen checkout.
