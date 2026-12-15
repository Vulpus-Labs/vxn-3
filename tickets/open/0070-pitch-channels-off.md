---
id: "0070"
title: "Pitch channels Off by default"
priority: high
created: 2026-12-15
epic: E010
depends: []
---

## Summary

The kick and toms default to pitch channels 2 to 5 (ADR 0004), so a
drum part on any of those channels silently stops playing the note
map. The troubleshooting chapter has to explain it, and the reference
contradicts itself: the every-voice table prints the declared default
(Off) while the voice defaults list channels 2 to 5. From an outside
review (2026-12-15). Default all four to Off: playing a voice at pitch
becomes something the player turns on.

## Acceptance criteria

- [ ] `def.rs`: the kick's and toms' `pitch_channel` overrides gone;
      every voice defaults to Off. Re-blessed `PARAMETERS.md`; the
      ledger unchanged (no id moves).
- [ ] ADR 0004's defaults updated (its "channels 2–5 stop playing the
      note map" consequence goes).
- [ ] Factory presets that rely on the old defaults checked; any that
      should pitch a voice set it themselves.
- [ ] Manual: chapter 8's MIDI channels section and chapter 11's entry
      rewritten for Off; the reference agrees with itself.
