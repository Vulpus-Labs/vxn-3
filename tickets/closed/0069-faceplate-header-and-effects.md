---
id: "0069"
title: "The header's name and the effects' layout"
priority: high
created: 2026-12-12
epic: E010
depends: []
---

## Summary

The user's last faceplate changes before release: a name with more
character, HERR DOKTOR beside it in place of DRUM MACHINE, and the
effects section rearranged around each effect's time and output.

## Acceptance criteria

- [x] VXN-3 whole, larger; beside it three rising bars in strong
      colours, a step per layer; then HERR DOKTOR, larger, centred on the
      name's capitals. Not like any other maker's mark.
- [x] Reverb and echo: Hold and Time at the top left, Sync under each;
      Ret HP/Return and Drive/Level beside the OUT meter; the reverb's
      Mode lever at the top right.
- [x] The smudge over the Mode lever gone.
- [x] Plate re-baked (0 overlaps), snapshots re-blessed, the manual's
      tour updated.

## Close-out (2026-12-12)

- `layout.rs`: the name at 30 with tracking 5, placed by the printed
  plate's type as measured from a bake (capitals 0.50 of the size
  tall, VXN-3 78.5 wide); the bars 5 wide, a third, two thirds and all
  of the capitals tall, in #c8641a, #2c7fa3 and #a8457f; HERR DOKTOR at
  14.
- The smudge was the lever's shadow from the rim light, low in front:
  thrown down, the lever cast it up its skin's frame, where the plate
  under it has none. `faceplate.py` bakes the lever without the rim's
  shadow; the frame's top now peaks at alpha 11, from 36.
- Then (the user, the same day): the Mode lever at the top right, over
  the OUT meter, where the row had room, not under Sync.
