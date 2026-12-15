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

- [x] `def.rs`: the kick's and toms' `pitch_channel` overrides gone;
      every voice defaults to Off. Re-blessed `PARAMETERS.md`; the
      ledger unchanged (no id moves).
- [x] ADR 0004's defaults updated (its "channels 2–5 stop playing the
      note map" consequence goes).
- [x] Factory presets that rely on the old defaults checked; any that
      should pitch a voice set it themselves.
- [x] Manual: chapter 8's MIDI channels section and chapter 11's entry
      rewritten for Off; the reference agrees with itself.

## Close-out (2026-12-15)

- `def.rs`: the kick's and toms' `pitch_channel` overrides removed; Off
  everywhere. Ledger unchanged; `PARAMETERS.md` and
  `manual/generated/parameters.typ` re-blessed.
- No factory preset pitched a voice on purpose (Miami Bass and Pitched
  Metal tune by Tune). The 27 presets that carried the old defaults now
  store Off; re-blessed from `presets.rs`.
- Tests: `typed.rs` checks Off on every voice; `notes.rs` checks no
  channel is pitched by default and that channels set by hand pitch;
  `tests/pitched.rs` sets the kick to 2 and the low tom to 3 itself.
  Nine editor snapshots re-blessed: the kick's and toms' PITCH CH reads
  Off.
- ADR 0004 §1 and its consequences updated. Manual: chapter 8 loses the
  note table's pitch-channel column and says the map plays on every
  channel; chapter 11's entry applies only once a channel is set.
- The site's hardware render (0068) still shows the kick's channel 2;
  rerender it with the cover.
