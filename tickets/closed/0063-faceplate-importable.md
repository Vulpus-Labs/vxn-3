---
id: "0063"
title: "faceplate.py importable, with lamps a script can light"
priority: medium
created: 2026-12-09
epic: E007
depends: ["0047"]
---

## Summary

A render of the hardware playing music (lamps flashing on hits, meters
moving) wants `blender/faceplate.py`'s builder without its command line,
and the pads' and meters' lamps as materials it can change frame by
frame. Importing the script ran `main()`, and its lamps share materials
by state (`pad heard`, `seg <colour> <lit>`), merged into one object per
material.

## Acceptance criteria

- [x] Importing `faceplate.py` builds and renders nothing; `blender -P`
      runs it as before.
- [x] `options(argv)` takes the options as a list; `hardware(o)` builds
      the scene, controls and art without rendering.
- [x] `--live`: each pad's material is its own (`pad <voice>`), lit at
      full, and each meter segment's (`seg <meter> <i>`), so an importer
      sets their strengths.
- [x] Without `--live`, renders and the bake are unchanged.

## Close-out (2026-12-09)

`main()` runs only when `__name__ == "__main__"` (as `blender -P` runs
it). `hardware(o)` is the old `main()` up to the render, and `main()`
calls it; the bake still loads the font and bakes. `--live` gives 14
pad materials and one per meter segment (413 on the default pages; the
echo ladder is on the FX panel's second page, `--fx 1`). A pad's lamp
is its `Map Range` node's `To Max` (4.0 lit), `To Min` 0.12 of it; a
segment's is its `Emission Strength` (3.0 lit). The hero view still
builds with 0 overlaps; nothing changes without `--live`.
