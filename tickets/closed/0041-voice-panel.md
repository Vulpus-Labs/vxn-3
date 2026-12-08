---
id: "0041"
title: "The selected voice's controls at the top of the right column"
priority: medium
created: 2026-12-08
epic: E008
depends: ["0039"]
---

## Summary

The user (2026-12-08), after 0039's pop-up: "There's now a lot of
spare space on the right of the panel. Instead of pop-ups, show the
selected (via trigger at top) voice's controls in the top-right, and
move reverb controls down into panel with return controls."

## Acceptance criteria

- [x] The pads select a voice, and its controls show at the top of the
      right column; no pop-up.
- [x] The reverb and its return share one section, under the voice's.
- [x] Every parameter still has a control (`every_parameter_is_on_the_faceplate`).
- [x] Snapshots re-blessed and inspected.

## Close-out (2026-12-08)

The voice panel is an inline page group, `voice`, whose tabs are the
pads, as the voice pages' were before 0039: a press plays the voice
and selects it. Each page: Kit, Decay, Balance, Note; Drive, Tilt,
Transient, LEARN; the snare's macros. The mixer strips lost their
pop-up tabs and got their spacing back. The return's controls are
labelled RET HP and RETURN in the reverb's section. silkscreen keeps
its pop-up groups (0032); vxn-3 no longer uses them. ADR 0001 §9
updated.
