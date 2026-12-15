---
id: "0075"
title: "The effects' tabs read as tabs, and a PLAY key in the voice panel"
priority: medium
created: 2026-12-15
epic: E007
depends: []
---

## Summary

The user, 2026-12-15: the FX panel is a mess. The tab keys look like
the TO MAIN and SYNC switches, so it isn't clear that they change what
the panel shows; SYNC is tucked under the first knob and TO MAIN and
MODE float. And tuning a hit means clicking back and forth between the
voice panel's knobs and the voice's pad in the mixer.

## Acceptance criteria

- [x] Each FX page draws the whole title row: its effect's name in its
      colour with a bar under it, joined to the body; the other's name
      dimmed.
- [x] Both FX pages on one grid: the effect's sound along the top; SYNC,
      TO MAIN, then the output pair along the bottom; the meter down the
      last column.
- [x] A PLAY key in the voice panel plays the voice as its pad does
      (Shift accented), without changing the selected voice; tested.
- [x] Mocked up and approved before landing; re-baked with no overlaps;
      the manual's faceplate and outputs chapters follow.

## Close-out (2026-12-15)

Mocked up in the editor itself (baked and snapshotted) and approved.
The tab keys stay lamp keys (lit: shown); the title row moved into each
page's render, so the page under the keys says which is showing. PLAY
is `pad::Audition`, a binding sending the pad's `actions::audition`
request without being a tab; `tests/editor.rs` checks both velocities,
no undo entry, and that the page doesn't change.
