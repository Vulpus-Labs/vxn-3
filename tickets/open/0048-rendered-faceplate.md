---
id: "0048"
title: "The rendered faceplate in the editor"
priority: medium
created: 2026-12-08
epic: E007
depends: ["0047"]
---

## Summary

The user (2026-12-08), after the Blender model (0047): wire it into
the plugin, so the editor shows the rendered hardware in place of the
flat faceplate.

silkscreen's faceplate build already takes what this needs: local
`<image href>` links in the SVG (cached and tracked), and skins
(`Faceplate::skin`) for controls whose marker carries `data-skin`, a
knob as a fixed base and a top that turns, a key or toggle as off and
on.

- **Background.** `blender/faceplate.py` renders a top-down pass of
  the plate alone: panels, legends, wells, the knobs' black rings, the
  pads' rings unlit, fader slots and meter windows, no controls. The
  layout links it as the faceplate's art, at each scale (1×, 1.5×, 2×).
- **Skins.** The rubber knob (each size in use) as a knob skin: its
  base the shadow it casts, its top the knob and its pointer. Keys,
  toggles and the fx tabs off and on (lit). Fader caps, if silkscreen's
  fader takes a skin; else a ticket there.
- **Live lamps, drawn over the render.** A knob's LED arc follows its
  value, so vxn-3 draws it into the black ring's channel, as the flat
  knob draws its arc. `PadLamp` draws the pad's red ring and the
  green/amber glow through the pad's face over the rendered pad. The
  meters and displays keep their widgets, restyled to the render.
- **Lighting.** Straight down, the render reads flat: pick a light that
  gives the knobs and pads depth without shadows crossing legends.

Open questions: the bundle's size with bitmaps at three scales; whether
rendering belongs in the build (Blender is not a build dependency, so
the PNGs are probably committed, re-rendered by hand like the
snapshots, and checked as current); whether a hidden page's art can be
a bitmap per voice page (the voice pages' legends differ).

## Acceptance criteria

- [ ] The script renders the background and the skins' frames at each
      scale, into a committed directory, with one command.
- [ ] The layout links the background; the knobs, keys, toggles and
      tabs use the skins.
- [ ] Knob arcs, pad lamps, meters and displays drawn live over the
      render, lined up with it at each scale.
- [ ] A test fails when the committed renders are older than the
      layout they were made from.
- [ ] Snapshots re-blessed; the bundle's size recorded here.
