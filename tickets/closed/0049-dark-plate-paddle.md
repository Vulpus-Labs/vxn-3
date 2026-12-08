---
id: "0049"
title: "A dark matte plate, and the reverb mode a paddle switch"
priority: medium
created: 2026-12-08
epic: E007
depends: ["0048"]
---

## Summary

The user (2026-12-08), after the rendered faceplate (0048): the plate's
grey is too light. They asked for a much darker grey, with the knobs
staying light grey. They also asked that the Gated Reverb's mode switch
be a real rendered switch, a black plastic paddle, not the vector
selector.

Measured from the render, the panels came out at about 100 (sRGB) and
the knob bodies at about 80. Darker paint alone took the panels only to
72: the rest was the lights' specular reflection off the flat painted
faces. Darker paint and a matte finish (Principled's Specular IOR Level
from 0.5 to 0.1) take them to about 22, with the knobs unchanged at 91.
The previews kept the light's slight blue cast on the panels.

- **Plate.** Body `#131417` (from `#2b2d32`); panels `#111215` (from
  `#26282d`), the mixer `#0c0d0f` (from `#1c1d21`), wells `#08090a`
  (from `#17181b`), edges `#25272c` (from `#3b3e45`). The plate and
  everything printed on it are matte. The knob rubber and the light
  stay as they are.
- **Paddle.** A two-position selector becomes a paddle switch: a
  toggle control bound with `ParamSelector` and skinned with two
  frames, the paddle down then up, a frame per position. It throws up
  and down, since `ParamSelector` picks a position by height; legends
  above (the upper position) and below (the lower). In Blender, a
  black plastic paddle tilted on its pivot in a raised dark grey bezel.
  The bezel is on the plate, the paddle a skin frame with its shadow.

## Acceptance criteria

- [x] The plate, panels, mixer, wells and edges are the colours above,
      and matte; the knobs measure as before.
- [x] `reverb_mode` is a paddle switch, rendered, PLT up and NL down; a
      click on its upper half selects Plate, on its lower half
      Non-linear. A test checks that.
- [x] Re-baked, snapshots re-blessed, the plugin built and validated.

## Close-out (2026-12-08)

As planned. The plate's colours are in `layout.rs` (`PANEL`, `EDGE`,
`WELL`, `MIXER`, the plate's gradient) and `faceplate.py` (the plate
body); `matte()` sets Specular IOR Level 0.1 on the plate and every
printed ink. A two-position selector is drawn by `Plate::paddle`: a
14×20 toggle marker skinned `paddle`, bound with `ParamSelector`, its
legends above and below. In Blender the paddle is black plastic with
low specular (0.08): tilted at the front key, a glossier face mirrored
it grey. The bezel is a dark grey (`#2a2b30`), so the black paddle
reads against it. The frames carry the paddle's shadow; the bezel is
on the plate. `the_reverb_mode_paddle_throws_up_and_down` checks the
clicks. Re-baked (39 files), snapshots re-blessed, the plugin 14 MB
(VST3 18 MB), the validator passing.
