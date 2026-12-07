---
id: "0027"
title: "Editor: voice pages, audition pads, learn"
priority: medium
created: 2026-12-07
epic: E007
depends: ["0026", "0025"]
---

## Summary

Wire the faceplate: selecting a voice shows its page; clicking a pad auditions it through the engine; the note map's learn in the UI (ADR 0001 §9).

## Acceptance criteria

- [ ] Every parameter is reachable from the editor.
- [ ] Pads audition at a fixed velocity; Shift for accent.
- [ ] Snapshot and harness tests for page switching and learn.

## Progress (2026-12-07)

With 0026: the tabs switch pages (`every_page_draws_when_its_tab_is_pressed`),
each voice page has its LEARN button (`a_voices_learn_button_arms_its_note`).
Open: the tabs as audition pads (Shift for accent), and whether the
controls a layer's kind hides (the clap's and tambourine's body) count
against "every parameter reachable".
