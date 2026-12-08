---
id: "0051"
title: "The faceplate lit from above"
priority: medium
created: 2026-12-08
epic: E007
depends: ["0050"]
---

## Summary

The user (2026-12-08): the knobs' shadows fall above them, the pads'
below. The top view's key light is in front of the plate (screen
bottom), so every raised part throws its shadow up the screen; under
each pad the shadow is the knob's below it, thrown up into the gap,
which reads as the pad lit from the other side. The convention is light
from above.

- Move the key behind the plate's top edge, still past it (no flat face
  mirrors it), and steeper, so shadows fall down the screen and stay
  short: a soft rim under a knob, not a patch over its legend.
- The rim light to the front, opposite the key.
- Legends under a shadow still read at 1×; move any that don't.

## Acceptance criteria

- [x] Shadows fall down the screen for every raised part: knobs, keys,
      pads, faders, the lever.
- [x] Legends readable at 1×; the bake reports no overlaps.
- [x] Re-baked, snapshots re-blessed, the plugin built and validated.

## Close-out (2026-12-08)

`blender/faceplate.py`, top view: key at (cx − 0.1, cy + 0.3, 0.85) m
aimed just below centre, rim (power 6) moved to the front; the hero
view keeps its lights. Re-baked (0 overlaps); at 1× the knobs, keys,
pads, fader caps and lever all shade downward and every legend reads.
Snapshots re-blessed; fmt, clippy, doc and the workspace tests pass;
the bundle validates, 47 of 47.
