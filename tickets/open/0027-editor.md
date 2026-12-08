---
id: "0027"
title: "Editor: voice pages, audition pads, learn"
priority: medium
created: 2026-12-07
epic: E007
depends: ["0026", "0025", "silkscreen 0030"]
---

## Summary

Wire the faceplate: selecting a voice shows its page; clicking a pad auditions it through the engine; the note map's learn in the UI (ADR 0001 §9).

## Acceptance criteria

- [ ] Every parameter is reachable from the editor.
- [x] Pads audition at a fixed velocity; Shift for accent.
- [ ] Snapshot and harness tests for page switching and learn.

## Progress (2026-12-07)

With 0026: the tabs switch pages (`every_page_draws_when_its_tab_is_pressed`),
each voice page has its LEARN button (`a_voices_learn_button_arms_its_note`).
Open: the tabs as audition pads (Shift for accent), and whether the
controls a layer's kind hides (the clap's and tambourine's body) count
against "every parameter reachable".

The pads (2026-12-07): each voice tab is a `Pad`, playing its voice at
0.7, 1.0 with Shift, through silkscreen 0030's actions
(`a_voices_tab_plays_it_and_shift_accents_it`;
`an_audition_plays_its_voice_alone_and_learn_hears_nothing` in the
engine). Needs silkscreen 0.4.0.

Presets (2026-12-07): the header's preset strip (`preset.program`,
`action.save`, `action.save_as`, `action.init`), with
`init_returns_every_param_to_its_default`. A factory bank is not part
of this ticket.

Mute and solo (2026-12-08, the user): voice parameters `mute` and
`solo` (offsets 65, 66), M and S buttons on each mixer strip; ADR 0001
§9. Tests: `mute_and_solo_silence_a_voice_its_send_and_its_meter`
(engine), `the_mixers_mute_and_solo_buttons_latch` (editor).

Tab lamps (2026-12-08, the user): each voice tab's lamp flashes on its
voice's hits (`PadLamp`, engine values 1–14). Tests:
`each_voice_reports_its_hits_for_its_lamp` (engine),
`a_hit_flashes_its_voices_tab_lamp` (editor).
