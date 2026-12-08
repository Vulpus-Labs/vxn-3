---
id: "0048"
title: "The rendered faceplate in the editor"
priority: medium
created: 2026-12-08
epic: E007
depends: ["0047", "silkscreen 0033"]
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

- [x] The script renders the background and the skins' frames at each
      scale, into a committed directory, with one command.
- [x] The layout links the background; the knobs, keys, toggles and
      tabs use the skins.
- [x] Knob arcs, pad lamps, meters and displays drawn live over the
      render, lined up with it at each scale.
- [x] A test fails when the committed renders are older than the
      layout they were made from.
- [x] Snapshots re-blessed; the bundle's size recorded here.

## Progress (2026-12-08)

Built, but held open on the bundle's size. `Blender -b -P
blender/faceplate.py -- --bake` renders, a Blender process each (one
process for all of them grew until it segfaulted), into
`crates/vxn3/render/` (37 files, 5.3 MB): the plate without its moving
parts (knobs and keys left out of sight but casting their shadows),
each page's art where the SVG links it, each skin's frames, and
`STAMP`, the SVG's hash, which `the_renders_are_the_layouts` checks.
Everything renders once, at 2 px a unit; silkscreen scales it to 1×
and 1.5×.

- Knobs are cycled skins (`skin_cycle(_, 360)`): the pointer turns over
  a body that doesn't move, so the light stays put, not the base and
  turning top the summary planned. `RubberKnob` draws the arc in the
  ring; a knob's marker reaches `KNOB_RING` (4.5) past the knob.
- Pads are on the plate; a pad's marker reaches `PAD_RING` (3) past it,
  and `PadLamp` draws the red ring and the LED's glow over the render.
- Keys, toggles and the fx tabs: two frames, off and lit (mute amber,
  solo green, the rest orange). Fader: transparent tracks and the cap.
  The selector stays vector: silkscreen's sprite fader moves its cap
  up and down only.
- Meters: `MeterStyle` in the pads' green, amber and red, 24 segments.
  Displays: the theme is dark glass, lit cyan.
- Light: a high front key beyond the plate's edge, so no flat face
  mirrors it top down; shadows fall short and up. No legend overlaps.

The size: CLAP 6 MB → 83 MB, VST3 10 MB → 88 MB. silkscreen renders
each page as the whole faceplate, and each of the 16 pages carries the
rendered plate at three scales (2.66 MB a page at 2×). silkscreen 0033
crops pages to their region; with it the plugin should be about 20 MB.
Record the size and close when it lands.

silkscreen 0033 done (its branch `0033-page-crops`, unreleased).
Built against it through `[patch]`: the snapshots unchanged, CLAP
14 MB, VST3 18 MB, validator passing. To close: once silkscreen tags
it, bump the tag, re-bless if anything moves, record those figures in
the ADR.

## Close-out (2026-12-08)

silkscreen 0.5.1 crops pages to their region (its 0033); vxn-3 pins
it. Against the tag the snapshots don't move, and the bundle is CLAP
14 MB, VST3 18 MB (from 6 MB and 10 MB flat; 83 MB and 88 MB before
the crop), Steinberg's validator passing. The renders are 5.3 MB in
the repository. Of the open questions: the PNGs are committed and
checked by hash, not rendered in the build; each voice page is a
bitmap of its own; everything renders once, at 2×, and silkscreen
scales it to 1× and 1.5×. Deviations from the plan are in Progress
above: cycled knob skins, the selector left vector, a Blender process
per render.
