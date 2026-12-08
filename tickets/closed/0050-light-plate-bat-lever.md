---
id: "0050"
title: "A light grey plate with navy knobs, and the reverb mode a bat lever"
priority: medium
created: 2026-12-08
epic: E007
depends: ["0049"]
---

## Summary

The user (2026-12-08), after the dark plate (0049): swap it round, a
light grey plate with dark blue knobs. The mode switch should be a
paddle that sticks out of the faceplate with up and down positions you
can see, not a rocker; with 0049's switch it was very hard to tell
which way it was set.

- **Plate.** Light grey and matte (0049's finish kept). The sections a
  little lighter than the plate, edges mid grey, wells dark: recesses
  for the keys, displays and meters.
- **Knobs.** Rubber dark navy; the pointer, the black ring and its
  LEDs as they are.
- **Legends.** Dark on the light plate. The sections' accents are
  darker versions of themselves, to read on light grey. Legends printed
  on the dark keys stay light.
- **Lever.** A bat lever from a small round collar on the plate, no
  bezel: long, angled well out of the plate up (Plate) or down
  (Non-linear), so its set position shows. The marker is taller
  (16×32) for its reach, with the legends beside it at each end.

## Acceptance criteria

- [x] The plate light grey (about 190–210 sRGB as rendered), the knobs
      dark navy; legends dark and readable, light on the keys; no
      legend overlaps.
- [x] The mode switch a bat lever whose position reads at 1×: up and
      down look clearly different. Its click test passes.
- [x] Re-baked, snapshots re-blessed, the plugin built and validated.

## Close-out (2026-12-08)

Plate body `#8c8e92` matte; voice panel measures (208, 210, 217) in
`plate.png`, the knob rubber (69, 77, 128). Legends dark, accents
darkened (reverb `#2f4a9e`, echo `#7a5c0c`, bus `#a8441c`); `ON_KEY`
keeps the key legends light. The bake reports no overlaps.

The lever (`paddle()` in `blender/faceplate.py`): collar on the plate
layer, black lever at 38°, a shadow catcher under it and
`fade_edges` on each frame so the shadow does not end in a box. At 1×
it points plainly up or down. `the_reverb_mode_paddle_throws_up_and_down`
passes. fmt, clippy, doc and the workspace tests pass; the bundle (15 MB)
validates, 47 of 47.
