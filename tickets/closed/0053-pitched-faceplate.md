---
id: "0053"
title: "Pitched notes on the faceplate"
priority: medium
created: 2026-12-08
epic: E009
depends: ["0052"]
---

## Summary

The kick's and toms' Pitch Channel and Glide in their voice panels
(0041), shown only on those four voices (ADR 0004 §5).

## Acceptance criteria

- [x] CH (a stepped control, Off and 1–16) and GLIDE in the kick's and
      toms' voice panels; absent from the other ten.
- [x] The faceplate test's `awaiting` exemption (0052) removed.
- [x] `vxn3.svg` updated, the Blender bake rerun, no legend overlapping
      a control; snapshots re-blessed and inspected.

## Close-out (2026-12-08)

- The kick's and toms' voice panels: PITCH CH (a drop-down, Off and
  1–16) and GLIDE beside CHOKE on the third row, where the snare has
  its macros; the other ten voices have neither. `layout.rs` refuses a
  voice parameter on a voice that hasn't it (`.only`), naming the voice.
- `every_parameter_is_on_the_faceplate` follows `.only`; 0052's
  exemption is gone.
- `vxn3.svg` re-blessed; the bake rerun (Blender 5.2.2), no overlaps on
  the kick's, toms' or snare's pages. Renders that differed from the
  last bake only by noise (at most 2 levels) were left as they were:
  the change is the four pitched pages and the plate. Snapshots
  re-blessed and inspected: beyond the new plate's noise (under 8
  levels), only the kick's and toms' panels moved.
