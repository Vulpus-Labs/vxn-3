---
id: "0047"
title: "The faceplate in Blender, and room in the strips"
priority: medium
created: 2026-12-08
epic: E007
depends: ["0046"]
---

## Summary

The user (2026-12-08): "Time for a Blender version of the faceplate. The
pads for selecting/triggering drum sounds are translucent rubber, have a
red LED-lit ring around them indicating which one is selected, and
another LED behind the face that lights green/amber when triggered.
Knobs are plain rubber with illuminated rings around them."

Then, from the renders: a gap between the lit LED and the inner and
outer edges of the black ring round each knob; legends bigger and more
readable, without overlaps; and the strips less cramped, the faders and
meters much shorter.

## Acceptance criteria

- [x] A Blender script builds the faceplate from `vxn3.svg`: every
      control from its marker, the art printed on the plate.
- [x] Pads translucent rubber; a red ring lit round the selected
      voice's; an LED behind each face, green for a heard hit, amber
      for an unheard one (`PadLamp`'s colours).
- [x] Knobs plain rubber in a black ring, an LED arc inset in it to the
      knob's value, black either side.
- [x] Legends 1.5× the SVG's; the script reports any legend within
      0.5 mm of another or of a control, and none do.
- [x] The strips' faders 96 px (from 164), their knob rows 58 px apart
      (from 48); snapshots re-blessed.

## Close-out (2026-12-08)

`blender/faceplate.py` runs headless in Blender 5.2 (Cycles on the GPU,
about a minute a view at 128 samples): `--view top` (orthographic, the
SVG's framing), `hero` and `pads`, `--voice`, `--heard` and `--unheard`
for the lamps, `--blend` to keep the scene. Values on knobs, faders and
meters are fixed per control name, so renders repeat. It takes Jost from
silkscreen's checkout in cargo's git cache, or `--font`. Unshown pages'
controls are left out: the selected voice's page and one effects page
are built. The overlap check is 2D; at a low camera, tall controls
still hide the legends behind them, so the perspective views look down
steeply. ADR 0001 §9.
