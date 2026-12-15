---
id: "0074"
title: "The mixer's voices grouped and colour-coded"
priority: medium
created: 2026-12-15
epic: E007
depends: []
---

## Summary

The one-screen mixer reads as a wall of 84 identical knobs (outside
review, 2026-12-15). Grouping the strips and giving each group a colour
would make a voice quicker to find. Proposed groups, in the strips'
existing order: kick, snare, rim, clap; the three toms; hats, crash,
ride; cowbell, claves, tambourine. Colours to fit the plate and the
header's bars (#c8641a, #2c7fa3, #a8457f), original art.

## Acceptance criteria

- [x] Groups and colours agreed with the user.
- [x] `vxn3.svg`: a gap or rule between groups, and each group's colour
      on its strips (name plate, cap or lamp; decided from a render).
- [x] The selected voice's panel carries its group's colour.
- [x] Plate re-baked (0 overlaps), snapshots re-blessed, the manual's
      faceplate tour updated.

## Close-out (2026-12-15)

- The user chose mock-up A (a wash per group) over B (coloured name
  bars), with the proposed groups and colours: drums #c8641a, toms
  #a8457f, hats and cymbals #2c7fa3, percussion #5f8a3a (new; the
  others are the header's bars).
- `layout.rs`: `GROUPS` and `group()` (a voice without one fails the
  build, naming the fix); each group's strips washed with its colour
  at 8 % over the mixer's grey (`wash`, a solid ink: Blender has no
  transparency), a 2-unit stripe of the colour over the names, and a
  2-wide #3f4146 rule between groups. The voice panel's dash and title
  take the group's colour. `VOICE`'s ink retired.
- `faceplate.py`: a rect marked `data-layer="tint"` prints at 0.03,
  between the mixer and its wells.
- First render at 12 % read stronger than the mock-up, and the stripe
  under the names hid behind the pads' rings: 8 %, and the stripe over
  the names.
- Re-baked (0 overlaps), snapshots re-blessed, chapter 3's mixer tour
  names the groups.
